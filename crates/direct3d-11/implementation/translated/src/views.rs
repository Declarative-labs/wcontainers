//! Every view's description as both ways in carry it, read once here: render target, depth stencil, shader resource
//! and unordered access views.
//!
//! Each is its format, its dimension (`D3D11_RTV_DIMENSION`, `D3D11_DSV_DIMENSION`, `D3D_SRV_DIMENSION`,
//! `D3D11_UAV_DIMENSION`) and the words of its union, every member read from the same bytes;
//! [D3D11_RENDER_TARGET_VIEW_DESC](https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_render_target_view_desc),
//! [D3D11_DEPTH_STENCIL_VIEW_DESC](https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_depth_stencil_view_desc),
//! [D3D11_SHADER_RESOURCE_VIEW_DESC](https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_shader_resource_view_desc)
//! and [D3D11_UNORDERED_ACCESS_VIEW_DESC](https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_unordered_access_view_desc)
//! name which member each dimension reads. A depth stencil view's description also holds its read-only flags.

use std::rc::Rc;

use wcontainers_direct3d_11::enumerations::{
    D3D11_DSV_DIMENSION_TEXTURE1D, D3D11_DSV_DIMENSION_TEXTURE1DARRAY, D3D11_DSV_DIMENSION_TEXTURE2D,
    D3D11_DSV_DIMENSION_TEXTURE2DARRAY, D3D11_DSV_DIMENSION_TEXTURE2DMS, D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY, DsvDimension,
    D3D11_RTV_DIMENSION_BUFFER, D3D11_RTV_DIMENSION_TEXTURE1D, D3D11_RTV_DIMENSION_TEXTURE1DARRAY,
    D3D11_RTV_DIMENSION_TEXTURE2D, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, D3D11_RTV_DIMENSION_TEXTURE2DMS,
    D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY, D3D11_RTV_DIMENSION_TEXTURE3D, D3D11_UAV_DIMENSION_BUFFER,
    D3D11_UAV_DIMENSION_TEXTURE1D, D3D11_UAV_DIMENSION_TEXTURE1DARRAY, D3D11_UAV_DIMENSION_TEXTURE2D,
    D3D11_UAV_DIMENSION_TEXTURE2DARRAY, D3D11_UAV_DIMENSION_TEXTURE3D, D3D11_BUFFEREX_SRV_FLAG_RAW, RtvDimension, UavDimension,
};
use wcontainers_direct3d_common::enumerations::{
    D3D_SRV_DIMENSION_BUFFER, D3D_SRV_DIMENSION_BUFFEREX, D3D_SRV_DIMENSION_TEXTURE1D, D3D_SRV_DIMENSION_TEXTURE1DARRAY,
    D3D_SRV_DIMENSION_TEXTURE2D, D3D_SRV_DIMENSION_TEXTURE2DARRAY, D3D_SRV_DIMENSION_TEXTURE2DMS,
    D3D_SRV_DIMENSION_TEXTURE2DMSARRAY, D3D_SRV_DIMENSION_TEXTURE3D, D3D_SRV_DIMENSION_TEXTURECUBE,
    D3D_SRV_DIMENSION_TEXTURECUBEARRAY, SrvDimension,
};
use wcontainers_gpu::Gpu;

use crate::Device;
use crate::desc::{ViewDesc, ViewDim, bind};
use crate::error::{Error, Result};
use crate::object::{Resource, ShaderView, View};

/// The words of the description's union: its largest members' three (`D3D11_TEX2D_ARRAY_RTV`, `D3D11_TEX3D_RTV`).
///
/// Each member's first field is word 0, its second word 1, its third word 2.
pub type TargetWords = [u32; 3];

/// What a render target view's description names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// Levels and layers of a texture.
    Texture(ViewDesc),
    /// Elements of a buffer of `format`: the first and how many (`D3D11_BUFFER_RTV`).
    Buffer { format: u32, first: u32, count: u32 },
}

/// Why a description of no dimension `D3D11_RTV_DIMENSION` names is invalid.
const NO_DIMENSION: &str = "a render target view of no dimension D3D11_RTV_DIMENSION names";

/// Why a view's dimension and its resource's kind differ.
const OTHER_KIND: &str = "a render target view's dimension is not its resource's kind";

/// The view of one level and of `[first_layer, layer_count]`; a dimension that names no layers sees the first alone.
fn level(format: u32, dimension: ViewDim, first_mip: u32, [first_layer, layer_count]: [u32; 2]) -> ViewDesc {
    ViewDesc {
        format,
        dimension,
        first_mip,
        mip_count: SINGLE,
        first_layer,
        layer_count,
        read_only: Default::default(),
    }
}

/// A render target view of one level of a texture.
fn texture(format: u32, dimension: ViewDim, first_mip: u32, layers: [u32; 2]) -> Target {
    Target::Texture(level(format, dimension, first_mip, layers))
}

/// A render target view sees one level, and a dimension that names no layers sees the first alone.
const SINGLE: u32 = 1;
const FIRST_ALONE: [u32; 2] = [0, SINGLE];

/// What a description of `format`, `dimension` and union `words` names, each dimension reading its member.
pub fn render_target(format: u32, dimension: RtvDimension, [first, second, third]: TargetWords) -> Result<Target> {
    Ok(match dimension {
        D3D11_RTV_DIMENSION_BUFFER => Target::Buffer { format, first, count: second },
        D3D11_RTV_DIMENSION_TEXTURE1D => texture(format, ViewDim::Texture1D, first, FIRST_ALONE),
        D3D11_RTV_DIMENSION_TEXTURE1DARRAY => texture(format, ViewDim::Texture1DArray, first, [second, third]),
        D3D11_RTV_DIMENSION_TEXTURE2D => texture(format, ViewDim::Texture2D, first, FIRST_ALONE),
        D3D11_RTV_DIMENSION_TEXTURE2DARRAY => texture(format, ViewDim::Texture2DArray, first, [second, third]),
        D3D11_RTV_DIMENSION_TEXTURE2DMS => texture(format, ViewDim::Texture2DMS, Default::default(), FIRST_ALONE),
        D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY => {
            texture(format, ViewDim::Texture2DMSArray, Default::default(), [first, second])
        }
        D3D11_RTV_DIMENSION_TEXTURE3D => texture(format, ViewDim::Texture3D, first, [second, third]),
        _ => return Err(Error::InvalidArg(NO_DIMENSION)),
    })
}

/// The dimension and union words `GetDesc` answers for a view of a texture.
///
/// Each dimension answers its own member, the other words zero; a cube is answered as the 2D array it is drawn as.
pub fn render_target_back(view: &ViewDesc) -> (RtvDimension, TargetWords) {
    let (mip, first, size) = (view.first_mip, view.first_layer, view.layer_count);
    let none = Default::default();
    match view.dimension {
        ViewDim::Texture1D => (D3D11_RTV_DIMENSION_TEXTURE1D, [mip, none, none]),
        ViewDim::Texture1DArray => (D3D11_RTV_DIMENSION_TEXTURE1DARRAY, [mip, first, size]),
        ViewDim::Texture2D => (D3D11_RTV_DIMENSION_TEXTURE2D, [mip, none, none]),
        ViewDim::Texture2DMS => (D3D11_RTV_DIMENSION_TEXTURE2DMS, [none, none, none]),
        ViewDim::Texture2DMSArray => (D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY, [first, size, none]),
        ViewDim::Texture3D => (D3D11_RTV_DIMENSION_TEXTURE3D, [mip, first, size]),
        ViewDim::Texture2DArray | ViewDim::TextureCube | ViewDim::TextureCubeArray => {
            (D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [mip, first, size])
        }
    }
}

/// The words of a depth stencil view description's union: its largest member's three (`D3D11_TEX2D_ARRAY_DSV`).
///
/// Each member's first field is word 0, its second word 1, its third word 2.
pub type StencilWords = [u32; 3];

/// Why a description of no dimension `D3D11_DSV_DIMENSION` names is invalid.
const NO_STENCIL_DIMENSION: &str = "a depth stencil view of no dimension D3D11_DSV_DIMENSION names";

/// Why a depth stencil view of a buffer is invalid: a buffer has no depth (D3D11_DSV_DIMENSION names textures alone).
const STENCIL_OF_BUFFER: &str = "a depth stencil view of a buffer";

/// What a depth stencil description of `format`, `dimension`, read-only `flags` and union `words` names, each dimension
/// reading its member.
pub fn depth_stencil(format: u32, dimension: DsvDimension, flags: u32, [first, second, third]: StencilWords) -> Result<ViewDesc> {
    let view = match dimension {
        D3D11_DSV_DIMENSION_TEXTURE1D => level(format, ViewDim::Texture1D, first, FIRST_ALONE),
        D3D11_DSV_DIMENSION_TEXTURE1DARRAY => level(format, ViewDim::Texture1DArray, first, [second, third]),
        D3D11_DSV_DIMENSION_TEXTURE2D => level(format, ViewDim::Texture2D, first, FIRST_ALONE),
        D3D11_DSV_DIMENSION_TEXTURE2DARRAY => level(format, ViewDim::Texture2DArray, first, [second, third]),
        D3D11_DSV_DIMENSION_TEXTURE2DMS => level(format, ViewDim::Texture2DMS, Default::default(), FIRST_ALONE),
        D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY => level(format, ViewDim::Texture2DMSArray, Default::default(), [first, second]),
        _ => return Err(Error::InvalidArg(NO_STENCIL_DIMENSION)),
    };
    Ok(ViewDesc { read_only: flags, ..view })
}

/// The dimension, read-only flags and union words `GetDesc` answers for a depth stencil view.
///
/// Each dimension answers its own member, the other words zero; a view drawn as a 2D array (a cube's) is answered as one.
pub fn depth_stencil_back(view: &ViewDesc) -> (DsvDimension, u32, StencilWords) {
    let (mip, first, size) = (view.first_mip, view.first_layer, view.layer_count);
    let none = Default::default();
    let (dimension, words) = match view.dimension {
        ViewDim::Texture1D => (D3D11_DSV_DIMENSION_TEXTURE1D, [mip, none, none]),
        ViewDim::Texture1DArray => (D3D11_DSV_DIMENSION_TEXTURE1DARRAY, [mip, first, size]),
        ViewDim::Texture2D => (D3D11_DSV_DIMENSION_TEXTURE2D, [mip, none, none]),
        ViewDim::Texture2DMS => (D3D11_DSV_DIMENSION_TEXTURE2DMS, [none, none, none]),
        ViewDim::Texture2DMSArray => (D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY, [first, size, none]),
        ViewDim::Texture2DArray | ViewDim::TextureCube | ViewDim::TextureCubeArray | ViewDim::Texture3D => {
            (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, [mip, first, size])
        }
    };
    (dimension, view.read_only, words)
}

impl<B: Gpu> Device<B> {
    /// `CreateDepthStencilView` of `resource` as `given` names it, or of the whole of its first level.
    ///
    /// Only a texture has one; its levels and layers, format and flags are checked as every view's are.
    pub fn create_depth_stencil_view(&mut self, resource: &Resource<B>, given: Option<ViewDesc>) -> Result<Rc<View<B>>> {
        match resource {
            Resource::Texture(texture) => self.create_view(texture, given.as_ref(), bind::DEPTH_STENCIL),
            Resource::Buffer(_) => Err(Error::InvalidArg(STENCIL_OF_BUFFER)),
        }
    }
}

impl<B: Gpu> Device<B> {
    /// `CreateRenderTargetView` of `resource` as `given` names it, or of the whole of its first level.
    ///
    /// A buffer's view names its elements, a texture's its level and layers; a dimension of another kind is invalid.
    pub fn create_render_target_view(&mut self, resource: &Resource<B>, given: Option<Target>) -> Result<Rc<View<B>>> {
        match (resource, given) {
            (Resource::Buffer(buffer), Some(Target::Buffer { format, first, count })) => {
                self.create_buffer_target_view(buffer, format, first, count)
            }
            (Resource::Texture(texture), Some(Target::Texture(view))) => {
                self.create_view(texture, Some(&view), bind::RENDER_TARGET)
            }
            (Resource::Texture(texture), None) => self.create_view(texture, None, bind::RENDER_TARGET),
            _ => Err(Error::InvalidArg(OTHER_KIND)),
        }
    }
}

/// The words of a shader resource view description's union: its largest members' four (`D3D11_TEX2D_ARRAY_SRV`,
/// `D3D11_TEXCUBE_ARRAY_SRV`).
///
/// Each member's first field is word 0, its second word 1, and so on.
pub type ShaderWords = [u32; 4];

/// What a shader resource or an unordered access view's description names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shader {
    /// Levels and layers of a texture.
    Texture(ViewDesc),
    /// Elements of a buffer of `format`: the first, how many, and the flags of a `BUFFEREX` (`D3D11_BUFFEREX_SRV_FLAG`) or
    /// an unordered access view (`D3D11_BUFFER_UAV_FLAG`); a `BUFFER` shader resource view's are none.
    Buffer { format: u32, first: u32, count: u32, flags: u32 },
}

/// Why a description of no dimension `D3D_SRV_DIMENSION` names is invalid.
const NO_SHADER_DIMENSION: &str = "a shader resource view of no dimension D3D_SRV_DIMENSION names";

/// Why a description of no dimension `D3D11_UAV_DIMENSION` names is invalid.
const NO_ACCESS_DIMENSION: &str = "an unordered access view of no dimension D3D11_UAV_DIMENSION names";

/// Why a view's dimension and its resource's kind differ.
const OTHER_SHADER_KIND: &str = "a shader view's dimension is not its resource's kind";

/// A cube's faces: a cube view sees six layers, a cube array's `NumCubes` six each.
const CUBE_FACES: u32 = 6;

/// The view of `[first_mip, mip_count]` and of `[first_layer, layer_count]`.
fn levels(format: u32, dimension: ViewDim, [first_mip, mip_count]: [u32; 2], [first_layer, layer_count]: [u32; 2]) -> Shader {
    Shader::Texture(ViewDesc { format, dimension, first_mip, mip_count, first_layer, layer_count, read_only: Default::default() })
}

/// What a shader resource view description of `format`, `dimension` and union `words` names, each dimension reading its
/// member; a `BUFFEREX` keeps its flags (`D3D11_BUFFEREX_SRV_FLAG_RAW`), a `BUFFER` has none.
pub fn shader_resource(format: u32, dimension: SrvDimension, [first, second, third, fourth]: ShaderWords) -> Result<Shader> {
    let all = Default::default();
    Ok(match dimension {
        D3D_SRV_DIMENSION_BUFFER => Shader::Buffer { format, first, count: second, flags: Default::default() },
        D3D_SRV_DIMENSION_BUFFEREX => Shader::Buffer { format, first, count: second, flags: third },
        D3D_SRV_DIMENSION_TEXTURE1D => levels(format, ViewDim::Texture1D, [first, second], FIRST_ALONE),
        D3D_SRV_DIMENSION_TEXTURE1DARRAY => levels(format, ViewDim::Texture1DArray, [first, second], [third, fourth]),
        D3D_SRV_DIMENSION_TEXTURE2D => levels(format, ViewDim::Texture2D, [first, second], FIRST_ALONE),
        D3D_SRV_DIMENSION_TEXTURE2DARRAY => levels(format, ViewDim::Texture2DArray, [first, second], [third, fourth]),
        D3D_SRV_DIMENSION_TEXTURE2DMS => levels(format, ViewDim::Texture2DMS, [all, SINGLE], FIRST_ALONE),
        D3D_SRV_DIMENSION_TEXTURE2DMSARRAY => levels(format, ViewDim::Texture2DMSArray, [all, SINGLE], [first, second]),
        D3D_SRV_DIMENSION_TEXTURE3D => levels(format, ViewDim::Texture3D, [first, second], FIRST_ALONE),
        D3D_SRV_DIMENSION_TEXTURECUBE => levels(format, ViewDim::TextureCube, [first, second], [all, CUBE_FACES]),
        D3D_SRV_DIMENSION_TEXTURECUBEARRAY => {
            levels(format, ViewDim::TextureCubeArray, [first, second], [third, fourth.saturating_mul(CUBE_FACES)])
        }
        _ => return Err(Error::InvalidArg(NO_SHADER_DIMENSION)),
    })
}

/// The dimension and union words `GetDesc` answers for a shader resource view of a texture.
///
/// Each dimension answers its own member, the other words zero; a cube array answers its first face and whole cubes.
pub fn shader_resource_back(view: &ViewDesc) -> (SrvDimension, ShaderWords) {
    let (mip, mips, first, size) = (view.first_mip, view.mip_count, view.first_layer, view.layer_count);
    let none = Default::default();
    match view.dimension {
        ViewDim::Texture1D => (D3D_SRV_DIMENSION_TEXTURE1D, [mip, mips, none, none]),
        ViewDim::Texture1DArray => (D3D_SRV_DIMENSION_TEXTURE1DARRAY, [mip, mips, first, size]),
        ViewDim::Texture2D => (D3D_SRV_DIMENSION_TEXTURE2D, [mip, mips, none, none]),
        ViewDim::Texture2DArray => (D3D_SRV_DIMENSION_TEXTURE2DARRAY, [mip, mips, first, size]),
        ViewDim::Texture2DMS => (D3D_SRV_DIMENSION_TEXTURE2DMS, [none, none, none, none]),
        ViewDim::Texture2DMSArray => (D3D_SRV_DIMENSION_TEXTURE2DMSARRAY, [first, size, none, none]),
        ViewDim::Texture3D => (D3D_SRV_DIMENSION_TEXTURE3D, [mip, mips, none, none]),
        ViewDim::TextureCube => (D3D_SRV_DIMENSION_TEXTURECUBE, [mip, mips, none, none]),
        ViewDim::TextureCubeArray => (D3D_SRV_DIMENSION_TEXTURECUBEARRAY, [mip, mips, first, size / CUBE_FACES]),
    }
}

/// The words of an unordered access view description's union: its largest members' three (`D3D11_BUFFER_UAV`,
/// `D3D11_TEX2D_ARRAY_UAV`, `D3D11_TEX3D_UAV`).
///
/// Each member's first field is word 0, its second word 1, its third word 2.
pub type AccessWords = [u32; 3];

/// What an unordered access view description of `format`, `dimension` and union `words` names, each dimension reading
/// its member: one level of a texture (a 3D one's `FirstWSlice` and `WSize` as its layers), or a buffer's elements with
/// their flags (`D3D11_BUFFER_UAV_FLAG`).
pub fn unordered_access(format: u32, dimension: UavDimension, [first, second, third]: AccessWords) -> Result<Shader> {
    Ok(match dimension {
        D3D11_UAV_DIMENSION_BUFFER => Shader::Buffer { format, first, count: second, flags: third },
        D3D11_UAV_DIMENSION_TEXTURE1D => levels(format, ViewDim::Texture1D, [first, SINGLE], FIRST_ALONE),
        D3D11_UAV_DIMENSION_TEXTURE1DARRAY => levels(format, ViewDim::Texture1DArray, [first, SINGLE], [second, third]),
        D3D11_UAV_DIMENSION_TEXTURE2D => levels(format, ViewDim::Texture2D, [first, SINGLE], FIRST_ALONE),
        D3D11_UAV_DIMENSION_TEXTURE2DARRAY => levels(format, ViewDim::Texture2DArray, [first, SINGLE], [second, third]),
        D3D11_UAV_DIMENSION_TEXTURE3D => levels(format, ViewDim::Texture3D, [first, SINGLE], [second, third]),
        _ => return Err(Error::InvalidArg(NO_ACCESS_DIMENSION)),
    })
}

/// The dimension and union words `GetDesc` answers for an unordered access view of a texture.
///
/// Each dimension answers its own member, the other words zero.
pub fn unordered_access_back(view: &ViewDesc) -> (UavDimension, AccessWords) {
    let (mip, first, size) = (view.first_mip, view.first_layer, view.layer_count);
    let none = Default::default();
    match view.dimension {
        ViewDim::Texture1D => (D3D11_UAV_DIMENSION_TEXTURE1D, [mip, none, none]),
        ViewDim::Texture1DArray => (D3D11_UAV_DIMENSION_TEXTURE1DARRAY, [mip, first, size]),
        ViewDim::Texture2D => (D3D11_UAV_DIMENSION_TEXTURE2D, [mip, none, none]),
        ViewDim::Texture3D => (D3D11_UAV_DIMENSION_TEXTURE3D, [mip, first, size]),
        ViewDim::Texture2DArray
        | ViewDim::Texture2DMS
        | ViewDim::Texture2DMSArray
        | ViewDim::TextureCube
        | ViewDim::TextureCubeArray => (D3D11_UAV_DIMENSION_TEXTURE2DARRAY, [mip, first, size]),
    }
}

impl<B: Gpu> Device<B> {
    /// `CreateShaderResourceView` of `resource` as `given` names it, or of the whole of it.
    ///
    /// A buffer's view names its elements (raw where `D3D11_BUFFEREX_SRV_FLAG_RAW` says), a texture's its levels and
    /// layers; a dimension of another kind is invalid, and a buffer needs a description.
    pub fn create_shader_resource_view(&mut self, resource: &Resource<B>, given: Option<Shader>) -> Result<Rc<ShaderView<B>>> {
        match (resource, given) {
            (Resource::Buffer(buffer), Some(Shader::Buffer { format, first, count, flags })) => {
                let raw = flags & D3D11_BUFFEREX_SRV_FLAG_RAW.0.cast_unsigned() != 0;
                self.create_buffer_srv(buffer, format, first, count, raw)
            }
            (Resource::Texture(texture), Some(Shader::Texture(view))) => {
                Ok(Rc::new(ShaderView::Texture(self.create_view(texture, Some(&view), bind::SHADER_RESOURCE)?)))
            }
            (Resource::Texture(texture), None) => {
                Ok(Rc::new(ShaderView::Texture(self.create_view(texture, None, bind::SHADER_RESOURCE)?)))
            }
            _ => Err(Error::InvalidArg(OTHER_SHADER_KIND)),
        }
    }

    /// `CreateUnorderedAccessView` of `resource` as `given` names it, or of the whole of its first level.
    ///
    /// A buffer's view names its elements and flags, a texture's one level and its layers; a dimension of another kind is
    /// invalid, and a buffer needs a description.
    pub fn create_unordered_access_view(&mut self, resource: &Resource<B>, given: Option<Shader>) -> Result<Rc<ShaderView<B>>> {
        match (resource, given) {
            (Resource::Buffer(buffer), Some(Shader::Buffer { format, first, count, flags })) => {
                self.create_buffer_uav(buffer, format, first, count, flags)
            }
            (Resource::Texture(texture), Some(Shader::Texture(view))) => self.create_texture_uav(texture, Some(&view)),
            (Resource::Texture(texture), None) => self.create_texture_uav(texture, None),
            _ => Err(Error::InvalidArg(OTHER_SHADER_KIND)),
        }
    }
}

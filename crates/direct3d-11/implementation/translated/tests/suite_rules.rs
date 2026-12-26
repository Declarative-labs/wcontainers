//! The generated conformance suite's own rules, on an implementation of the served form of this test's: a call that
//! panics is noted as one, never as a call not made (which the served tests take for a method no program can call).

use wcontainers_component_object_model::structures::{HResult, Hmodule};
use wcontainers_direct3d_11::enumerations::CreateDeviceFlag;
use wcontainers_direct3d_11::names::{DEVICE_KIND, ID3D11_DEVICE_GET_EXCEPTION_MODE, ID3D11_DEVICE_GET_FEATURE_LEVEL};
use wcontainers_direct3d_11_served::{Served, ServedDevice, ServedDeviceContext};
use wcontainers_direct3d_11_translated::served::MappedBytes;
use wcontainers_direct3d_common::enumerations::{D3D_FEATURE_LEVEL_11_0, DriverType, FeatureLevel};

/// A library whose device answers every method by refusing but GetExceptionMode, which panics: the suite notes a call that
/// panicked as one, never as one not called.
struct Panicking;

impl wcontainers_direct3d_11_served::Serve for Panicking {
    type AuthenticatedChannel = std::convert::Infallible;
    type BlendState = std::convert::Infallible;
    type Buffer = std::convert::Infallible;
    type ClassInstance = std::convert::Infallible;
    type ClassLinkage = std::convert::Infallible;
    type CommandList = std::convert::Infallible;
    type ComputeShader = std::convert::Infallible;
    type Counter = std::convert::Infallible;
    type CryptoSession = std::convert::Infallible;
    type Debug = std::convert::Infallible;
    type DepthStencilState = std::convert::Infallible;
    type DepthStencilView = std::convert::Infallible;
    type Device = u8;
    type DeviceContext = u8;
    type DomainShader = std::convert::Infallible;
    type Fence = std::convert::Infallible;
    type GeometryShader = std::convert::Infallible;
    type HullShader = std::convert::Infallible;
    type InfoQueue = std::convert::Infallible;
    type InputLayout = std::convert::Infallible;
    type Multithread = std::convert::Infallible;
    type PixelShader = std::convert::Infallible;
    type Predicate = std::convert::Infallible;
    type Query = std::convert::Infallible;
    type RasterizerState = std::convert::Infallible;
    type RefDefaultTrackingOptions = std::convert::Infallible;
    type RefTrackingOptions = std::convert::Infallible;
    type RenderTargetView = std::convert::Infallible;
    type SamplerState = std::convert::Infallible;
    type ShaderResourceView = std::convert::Infallible;
    type ShaderTrace = std::convert::Infallible;
    type ShaderTraceFactory = std::convert::Infallible;
    type SwitchToRef = std::convert::Infallible;
    type Texture1D = std::convert::Infallible;
    type Texture2D = std::convert::Infallible;
    type Texture3D = std::convert::Infallible;
    type TracingDevice = std::convert::Infallible;
    type UnorderedAccessView = std::convert::Infallible;
    type VertexShader = std::convert::Infallible;
    type VideoContext = std::convert::Infallible;
    type VideoDecoder = std::convert::Infallible;
    type VideoDecoderOutputView = std::convert::Infallible;
    type VideoDevice = std::convert::Infallible;
    type VideoProcessor = std::convert::Infallible;
    type VideoProcessorEnumerator = std::convert::Infallible;
    type VideoProcessorInputView = std::convert::Infallible;
    type VideoProcessorOutputView = std::convert::Infallible;
    type DeviceContextState = std::convert::Infallible;
    type UserDefinedAnnotation = std::convert::Infallible;
    type Direct3DCommonBlob = std::convert::Infallible;
    type Direct3DCommonDestructionNotifier = std::convert::Infallible;
    type DirectXGraphicsInfrastructureAdapter = std::convert::Infallible;
    type DirectXGraphicsInfrastructureDebug = std::convert::Infallible;
    type DirectXGraphicsInfrastructureDecodeSwapChain = std::convert::Infallible;
    type DirectXGraphicsInfrastructureDevice = std::convert::Infallible;
    type DirectXGraphicsInfrastructureDisplayControl = std::convert::Infallible;
    type DirectXGraphicsInfrastructureFactory = std::convert::Infallible;
    type DirectXGraphicsInfrastructureFactoryMedia = std::convert::Infallible;
    type DirectXGraphicsInfrastructureInfoQueue = std::convert::Infallible;
    type DirectXGraphicsInfrastructureKeyedMutex = std::convert::Infallible;
    type DirectXGraphicsInfrastructureOutput = std::convert::Infallible;
    type DirectXGraphicsInfrastructureOutputDuplication = std::convert::Infallible;
    type DirectXGraphicsInfrastructureResource = std::convert::Infallible;
    type DirectXGraphicsInfrastructureSurface = std::convert::Infallible;
    type DirectXGraphicsInfrastructureSwapChain = std::convert::Infallible;
    type DirectXGraphicsInfrastructureSwapChainMedia = std::convert::Infallible;
    type DirectXGraphicsInfrastructureGraphicsAnalysis = std::convert::Infallible;
    type Mapped = MappedBytes;

    fn direct_3d11_create_device(
        &self,
        _adapter: Option<&wcontainers_direct3d_11_served::ServedDirectXGraphicsInfrastructureAdapter<Self>>,
        _driver_type: DriverType,
        _software: Hmodule,
        _flags: CreateDeviceFlag,
        _feature_levels: &[FeatureLevel],
        _sdk_version: u32,
    ) -> Result<(ServedDevice<Self>, FeatureLevel, ServedDeviceContext<Self>), HResult> {
        Ok((ServedDevice(u8::MIN), D3D_FEATURE_LEVEL_11_0, ServedDeviceContext(u8::MIN)))
    }

    fn device_device_get_exception_mode(_object: &u8) -> u32 {
        panic!("a method that panics")
    }
}

#[test]
fn the_suite_notes_a_call_that_panicked_as_one() {
    let answers = wcontainers_direct3d_11_conformance::drives::every_answer_of(&wcontainers_direct3d_11_conformance::suite(), Served(Panicking));
    let panicked = format!("{ID3D11_DEVICE_GET_EXCEPTION_MODE} on {DEVICE_KIND}: panicked");
    let answered = format!("{ID3D11_DEVICE_GET_FEATURE_LEVEL} on {DEVICE_KIND} -> ");
    assert!(answers.contains(&panicked), "{answers:?}");
    assert!(answers.iter().any(|line| line.starts_with(&answered)), "{answers:?}");
}

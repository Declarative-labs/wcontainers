/* The headers the C between the glues is compiled against: the Windows SDK's, as MinGW-w64 has them, and what those lack. */
#ifndef HEADERS_H
#define HEADERS_H

#define WIDL_EXPLICIT_AGGREGATE_RETURNS
#include "windows_types.h"

#include <winerror.h>
#include <d3dcommon.h>
#include <dxgi1_6.h>
#include <dxgidebug.h>
#include <d3d11_4.h>
#include <d3d11sdklayers.h>
#include <d3d11shader.h>
/* (Each is without a member of a newer SDK: newer.h has it whole.) */
#define D3D12_UNORDERED_ACCESS_VIEW_DESC OLDER_UNORDERED_ACCESS_VIEW_DESC
#define D3D12_INDIRECT_ARGUMENT_DESC OLDER_INDIRECT_ARGUMENT_DESC
#define D3D12_COMMAND_SIGNATURE_DESC OLDER_COMMAND_SIGNATURE_DESC
#define D3D12_RENDER_PASS_BEGINNING_ACCESS OLDER_RENDER_PASS_BEGINNING_ACCESS
#define D3D12_RENDER_PASS_ENDING_ACCESS OLDER_RENDER_PASS_ENDING_ACCESS
#define D3D12_RENDER_PASS_RENDER_TARGET_DESC OLDER_RENDER_PASS_RENDER_TARGET_DESC
#define D3D12_RENDER_PASS_DEPTH_STENCIL_DESC OLDER_RENDER_PASS_DEPTH_STENCIL_DESC
#define D3D12_VERSIONED_ROOT_SIGNATURE_DESC OLDER_VERSIONED_ROOT_SIGNATURE_DESC
#include <d3d12.h>
#include <d3d12sdklayers.h>
#include <d3d12shader.h>

/* The header's ID3DBlob is its ID3D10Blob by another name. */
typedef struct ID3D10BlobVtbl ID3DBlobVtbl;

#include "absent.h"
#include "newer.h"

#endif

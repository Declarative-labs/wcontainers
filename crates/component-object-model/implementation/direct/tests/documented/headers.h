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
#include <d3d12.h>
#include <d3d12sdklayers.h>
#include <d3d12shader.h>

/* The header's ID3DBlob is its ID3D10Blob by another name. */
typedef struct ID3D10BlobVtbl ID3DBlobVtbl;

#include "absent.h"

#endif

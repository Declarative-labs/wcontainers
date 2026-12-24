/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
   The hostile C caller (tools/api-crate-generator/src/glue_c_caller.rs). */

#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { CALLS, SWEPT, SKIPPED, SUCCEEDED, FAILED, ADOPTED, RELEASED, STALE_THIS, WRONG_THIS, NULL_THIS, GARBAGE_THIS, BIG_COUNTS, PAST_LIMIT, NULL_POINTERS, EXPORTS_CALLED, QUERY_INTERFACES, QUERY_LEFT_POINTER, REFUSED, REFUSED_WRONG, NULL_OUTS, NULL_OUT_ACCEPTED, CHECKED_CALLS, CHECKED_ACCEPTED, ANSWERED, ANSWERED_WRONG, DESCRIPTORS_PASSED, OUTS_COMPARED, OUTS_DROPPED, ADDRESSES_PASSED, FAILED_OUTS, FAILED_OUT_WRONG, NULL_RIIDS, NULL_RIID_ACCEPTED, STARTS_ANSWERED, ADDRESSES_ANSWERED, MADE_ANSWERED, COUNTED };

typedef struct GuidAbi { uint32_t data1; uint16_t data2, data3; uint8_t data4[8]; } GuidAbi;

#define POOL 24
#define STALE 64

typedef struct State State;
static int is_a(int have, int want);

/* The caller's own COM object, foreign to the glue: answers no interface, counts its references. */
typedef struct Foreign { void **table; atomic_long references; } Foreign;
static int32_t foreign_query(void *self, const uint8_t *riid, void **out) { (void)self; (void)riid; if (out) *out = NULL; return (int32_t)0x80004002u; }
static uint32_t foreign_add_ref(void *self) { return (uint32_t)atomic_fetch_add(&((Foreign *)self)->references, 1) + 1; }
static uint32_t foreign_release(void *self) { return (uint32_t)atomic_fetch_sub(&((Foreign *)self)->references, 1) - 1; }
static void *FOREIGN_TABLE[3] = {(void *)foreign_query, (void *)foreign_add_ref, (void *)foreign_release};
static Foreign FOREIGN = {FOREIGN_TABLE, 1};
#define INTERFACES 140
#define MOST 65536u
#define MOST_BYTES 16777216u
#define CHECKED_BIT 32
#define NULL_RIID_BIT 33
#define NULL_TRIES 1024
#define LIMIT_TRIES 4096

static const uint8_t IIDS[INTERFACES][16] = {
    {0x08, 0xfb, 0xa5, 0x8b, 0x95, 0x51, 0xe2, 0x40, 0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02}, /* ID3DBlob */
    {0x9a, 0xb3, 0x6e, 0xa0, 0xda, 0x50, 0x5b, 0x42, 0x8c, 0x31, 0x4e, 0xec, 0xd6, 0xc2, 0x70, 0xf3}, /* ID3DDestructionNotifier */
    {0xcd, 0xd0, 0x35, 0x4b, 0x15, 0x1e, 0x58, 0x42, 0x9c, 0x98, 0x1b, 0x13, 0x33, 0xf6, 0xdd, 0x3b}, /* ID3D11Asynchronous */
    {0x08, 0xa3, 0x15, 0x30, 0xbd, 0xdc, 0xaa, 0x47, 0xa7, 0x47, 0x19, 0x24, 0x86, 0xd1, 0x4d, 0x4a}, /* ID3D11AuthenticatedChannel */
    {0xaa, 0x8f, 0xb6, 0x75, 0x7d, 0x34, 0x59, 0x41, 0x8f, 0x45, 0xa0, 0x64, 0x0f, 0x01, 0xcd, 0x9a}, /* ID3D11BlendState */
    {0xbe, 0xfa, 0x86, 0xcc, 0x55, 0xda, 0x1d, 0x40, 0x85, 0xe7, 0xe3, 0xc9, 0xde, 0x28, 0x77, 0xe9}, /* ID3D11BlendState1 */
    {0x85, 0x0b, 0x57, 0x48, 0xee, 0xd1, 0xcd, 0x4f, 0xa2, 0x50, 0xeb, 0x35, 0x07, 0x22, 0xb0, 0x37}, /* ID3D11Buffer */
    {0xaa, 0x7f, 0xcd, 0xa6, 0xb7, 0xb0, 0x2f, 0x4a, 0x94, 0x36, 0x86, 0x62, 0xa6, 0x57, 0x97, 0xcb}, /* ID3D11ClassInstance */
    {0xba, 0x7c, 0xf5, 0xdd, 0x43, 0x95, 0xe4, 0x46, 0xa1, 0x2b, 0xf2, 0x07, 0xa0, 0xfe, 0x7f, 0xed}, /* ID3D11ClassLinkage */
    {0xd1, 0xc4, 0x4b, 0xa2, 0x9e, 0x76, 0xf7, 0x43, 0x80, 0x13, 0x98, 0xff, 0x56, 0x6c, 0x18, 0xe2}, /* ID3D11CommandList */
    {0x6e, 0x19, 0x5b, 0x4f, 0xbd, 0xc2, 0x5e, 0x49, 0xbd, 0x01, 0x1f, 0xde, 0xd3, 0x8e, 0x49, 0x69}, /* ID3D11ComputeShader */
    {0xfb, 0x49, 0x8c, 0x6e, 0x71, 0xa3, 0x70, 0x47, 0xb4, 0x40, 0x29, 0x08, 0x60, 0x22, 0xb7, 0x41}, /* ID3D11Counter */
    {0xad, 0xf9, 0x32, 0x9b, 0xcc, 0xbd, 0xa6, 0x40, 0xa3, 0x9d, 0xd5, 0xc8, 0x65, 0x84, 0x57, 0x20}, /* ID3D11CryptoSession */
    {0x33, 0x22, 0xcf, 0x79, 0x36, 0x75, 0x48, 0x49, 0x9d, 0x36, 0x1e, 0x46, 0x92, 0xdc, 0x57, 0x60}, /* ID3D11Debug */
    {0xfb, 0x3e, 0x82, 0x03, 0x8f, 0x8d, 0x1c, 0x4e, 0x9a, 0xa2, 0xf6, 0x4b, 0xb2, 0xcb, 0xfd, 0xf1}, /* ID3D11DepthStencilState */
    {0x2a, 0xc9, 0xda, 0x9f, 0x76, 0x18, 0xc3, 0x48, 0xaf, 0xad, 0x25, 0xb9, 0x4f, 0x84, 0xa9, 0xb6}, /* ID3D11DepthStencilView */
    {0xdb, 0x6d, 0x6f, 0xdb, 0x77, 0xac, 0x88, 0x4e, 0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40}, /* ID3D11Device */
    {0x29, 0xfb, 0x4b, 0xa0, 0xef, 0x08, 0xd6, 0x43, 0xa4, 0x9c, 0xa9, 0xbd, 0xbd, 0xcb, 0xe6, 0x86}, /* ID3D11Device1 */
    {0xfa, 0xdf, 0x06, 0x9d, 0xe5, 0xd1, 0x07, 0x4d, 0x83, 0xa8, 0x1b, 0xb1, 0x23, 0xf2, 0xf8, 0x41}, /* ID3D11Device2 */
    {0x37, 0x8c, 0x5c, 0xa0, 0xc6, 0xd2, 0x32, 0x47, 0xb3, 0xa0, 0x9c, 0xe0, 0xb0, 0xdc, 0x9a, 0xe6}, /* ID3D11Device3 */
    {0x71, 0xab, 0x92, 0x89, 0xe6, 0x02, 0x8d, 0x4b, 0xba, 0x48, 0xb0, 0x56, 0xdc, 0xda, 0x42, 0xc4}, /* ID3D11Device4 */
    {0x02, 0xe2, 0xfd, 0x8f, 0xe7, 0xa0, 0xdf, 0x45, 0x9e, 0x01, 0xe8, 0x37, 0x80, 0x1b, 0x5e, 0xa0}, /* ID3D11Device5 */
    {0xc8, 0xe5, 0x41, 0x18, 0xb0, 0x16, 0x9b, 0x48, 0xbc, 0xc8, 0x44, 0xcf, 0xb0, 0xd5, 0xde, 0xae}, /* ID3D11DeviceChild */
    {0x6c, 0xa9, 0xbf, 0xc0, 0x89, 0xe0, 0xfb, 0x44, 0x8e, 0xaf, 0x26, 0xf8, 0x79, 0x61, 0x90, 0xda}, /* ID3D11DeviceContext */
    {0xaa, 0x6f, 0x2c, 0xbb, 0xfb, 0xb5, 0x82, 0x40, 0x8e, 0x6b, 0x38, 0x8b, 0x8c, 0xfa, 0x90, 0xe1}, /* ID3D11DeviceContext1 */
    {0x32, 0x5b, 0x0d, 0x42, 0x0c, 0xb9, 0xa4, 0x4d, 0xbe, 0xf0, 0x35, 0x9f, 0x6a, 0x24, 0xa8, 0x3a}, /* ID3D11DeviceContext2 */
    {0x1d, 0xc0, 0xe3, 0xb4, 0x9e, 0xe7, 0x37, 0x46, 0x91, 0xb2, 0x51, 0x0e, 0x9f, 0x4c, 0x9b, 0x8f}, /* ID3D11DeviceContext3 */
    {0xda, 0x00, 0x76, 0x91, 0x8c, 0xf5, 0x33, 0x4c, 0x98, 0xd8, 0x3e, 0x15, 0xb3, 0x90, 0xfa, 0x24}, /* ID3D11DeviceContext4 */
    {0x08, 0xc5, 0x82, 0xf5, 0x36, 0x0f, 0x0c, 0x49, 0x99, 0x77, 0x31, 0xee, 0xce, 0x26, 0x8c, 0xfa}, /* ID3D11DomainShader */
    {0xd1, 0xe9, 0xfd, 0xaf, 0xf7, 0x1d, 0xb7, 0x4b, 0x8a, 0x34, 0x0f, 0x46, 0x25, 0x1d, 0xab, 0x80}, /* ID3D11Fence */
    {0x96, 0x5b, 0x32, 0x38, 0xfb, 0xef, 0x22, 0x40, 0xba, 0x02, 0x2e, 0x79, 0x5b, 0x70, 0x27, 0x5c}, /* ID3D11GeometryShader */
    {0x61, 0x60, 0x5c, 0x8e, 0x8a, 0x62, 0x8e, 0x4c, 0x82, 0x64, 0xbb, 0xe4, 0x5c, 0xb3, 0xd5, 0xdd}, /* ID3D11HullShader */
    {0xb6, 0xdb, 0x43, 0x65, 0x48, 0x1b, 0xf5, 0x42, 0xab, 0x82, 0xe9, 0x7e, 0xc7, 0x43, 0x26, 0xf6}, /* ID3D11InfoQueue */
    {0xdc, 0x9d, 0x81, 0xe4, 0xf0, 0x4c, 0x25, 0x40, 0xbd, 0x26, 0x5d, 0xe8, 0x2a, 0x3e, 0x07, 0xb7}, /* ID3D11InputLayout */
    {0x00, 0x4e, 0x7e, 0x9b, 0x2c, 0x34, 0x06, 0x41, 0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0}, /* ID3D11Multithread */
    {0x0d, 0xe4, 0x82, 0xea, 0xdc, 0x51, 0x33, 0x4f, 0x93, 0xd4, 0xdb, 0x7c, 0x91, 0x25, 0xae, 0x8c}, /* ID3D11PixelShader */
    {0xdd, 0x76, 0xb5, 0x9e, 0x77, 0x9f, 0x86, 0x4d, 0x81, 0xaa, 0x8b, 0xab, 0x5f, 0xe4, 0x90, 0xe2}, /* ID3D11Predicate */
    {0x47, 0x07, 0xc0, 0xd6, 0xb7, 0x87, 0x5e, 0x42, 0xb8, 0x4d, 0x44, 0xd1, 0x08, 0x56, 0x0a, 0xfd}, /* ID3D11Query */
    {0x66, 0x47, 0x1b, 0x63, 0xdc, 0x36, 0x1d, 0x46, 0x8d, 0xb6, 0xc4, 0x7e, 0x13, 0xe6, 0x09, 0x16}, /* ID3D11Query1 */
    {0x81, 0xab, 0xb4, 0x9b, 0x1a, 0xab, 0x8f, 0x4d, 0xb5, 0x06, 0xfc, 0x04, 0x20, 0x0b, 0x6e, 0xe7}, /* ID3D11RasterizerState */
    {0xa6, 0xd7, 0x17, 0x12, 0x39, 0x50, 0x8c, 0x41, 0xb0, 0x42, 0x9c, 0xbe, 0x25, 0x6a, 0xfd, 0x6e}, /* ID3D11RasterizerState1 */
    {0xfb, 0x02, 0xbd, 0x6f, 0x9f, 0x20, 0xc4, 0x46, 0xb0, 0x59, 0x2e, 0xd1, 0x55, 0x86, 0xa6, 0xac}, /* ID3D11RasterizerState2 */
    {0x15, 0x66, 0x91, 0x03, 0x44, 0xc6, 0x8c, 0x41, 0x9b, 0xf4, 0x75, 0xdb, 0x5b, 0xe6, 0x3c, 0xa0}, /* ID3D11RefDefaultTrackingOptions */
    {0xdf, 0xac, 0x3d, 0x19, 0xb2, 0x0d, 0x05, 0x4c, 0xa5, 0x5c, 0xef, 0x06, 0xca, 0xc5, 0x6f, 0xd9}, /* ID3D11RefTrackingOptions */
    {0x67, 0xa0, 0xdb, 0xdf, 0x8d, 0x0b, 0x65, 0x48, 0x87, 0x5b, 0xd7, 0xb4, 0x51, 0x6c, 0xc1, 0x64}, /* ID3D11RenderTargetView */
    {0x23, 0x2e, 0xbe, 0xff, 0x11, 0xf0, 0x8a, 0x41, 0xac, 0x56, 0x5c, 0xee, 0xd7, 0xc5, 0xb9, 0x4b}, /* ID3D11RenderTargetView1 */
    {0xf3, 0x63, 0x8e, 0xdc, 0x2b, 0xd1, 0x52, 0x49, 0xb4, 0x7b, 0x5e, 0x45, 0x02, 0x6a, 0x86, 0x2d}, /* ID3D11Resource */
    {0x51, 0xea, 0x6f, 0xda, 0x4c, 0x56, 0x87, 0x44, 0x98, 0x10, 0xf0, 0xd0, 0xf9, 0xb4, 0xe3, 0xa5}, /* ID3D11SamplerState */
    {0xe0, 0x6f, 0xe0, 0xb0, 0x92, 0x81, 0x1a, 0x4e, 0xb1, 0xca, 0x36, 0xd7, 0x41, 0x47, 0x10, 0xb2}, /* ID3D11ShaderResourceView */
    {0x87, 0x8b, 0x30, 0x91, 0x40, 0x90, 0x1d, 0x41, 0x8c, 0x67, 0xc3, 0x92, 0x53, 0xce, 0x38, 0x02}, /* ID3D11ShaderResourceView1 */
    {0xe6, 0x13, 0xb0, 0x36, 0x11, 0x28, 0x45, 0x48, 0xba, 0xa7, 0xd6, 0x23, 0xfe, 0x0d, 0xf1, 0x04}, /* ID3D11ShaderTrace */
    {0x29, 0xd4, 0xba, 0x1f, 0xab, 0x66, 0xcc, 0x41, 0x96, 0x17, 0x66, 0x7a, 0xc1, 0x0e, 0x44, 0x59}, /* ID3D11ShaderTraceFactory */
    {0xe3, 0x37, 0xf3, 0x1e, 0xe7, 0x58, 0x83, 0x4f, 0xa6, 0x92, 0xdb, 0x22, 0x1f, 0x5e, 0xd4, 0x7e}, /* ID3D11SwitchToRef */
    {0x27, 0x5c, 0xfb, 0xf8, 0xb3, 0xc6, 0x75, 0x4f, 0xa4, 0xc8, 0x43, 0x9a, 0xf2, 0xef, 0x56, 0x4c}, /* ID3D11Texture1D */
    {0xf2, 0xaa, 0x15, 0x6f, 0x08, 0xd2, 0x89, 0x4e, 0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c}, /* ID3D11Texture2D */
    {0x51, 0x82, 0x21, 0x51, 0x33, 0x1e, 0x17, 0x46, 0x9c, 0xcb, 0x4d, 0x3a, 0x43, 0x67, 0xe7, 0xbb}, /* ID3D11Texture2D1 */
    {0x6e, 0x86, 0x7e, 0x03, 0x6d, 0xf5, 0x57, 0x43, 0xa8, 0xaf, 0x9d, 0xab, 0xbe, 0x6e, 0x25, 0x0e}, /* ID3D11Texture3D */
    {0x83, 0x16, 0x71, 0x0c, 0x53, 0x28, 0x46, 0x48, 0x9b, 0xb0, 0xf3, 0xe6, 0x06, 0x39, 0xe4, 0x6a}, /* ID3D11Texture3D1 */
    {0x71, 0xc7, 0x11, 0x19, 0x87, 0x15, 0x3e, 0x41, 0xa7, 0xe0, 0xfb, 0x26, 0xc3, 0xde, 0x02, 0x68}, /* ID3D11TracingDevice */
    {0x09, 0xf5, 0xac, 0x28, 0x5c, 0x7f, 0xf6, 0x48, 0x86, 0x11, 0xf3, 0x16, 0x01, 0x0a, 0x63, 0x80}, /* ID3D11UnorderedAccessView */
    {0x53, 0x61, 0x3b, 0x7b, 0x86, 0xa8, 0x44, 0x45, 0xab, 0x37, 0x65, 0x37, 0xc8, 0x50, 0x04, 0x03}, /* ID3D11UnorderedAccessView1 */
    {0x64, 0x1d, 0x30, 0x3b, 0x78, 0xd6, 0x89, 0x42, 0x88, 0x97, 0x22, 0xf8, 0x92, 0x8b, 0x72, 0xf3}, /* ID3D11VertexShader */
    {0x45, 0x1c, 0xf2, 0x61, 0x0e, 0x3c, 0x74, 0x4a, 0x9c, 0xea, 0x67, 0x10, 0x0d, 0x9a, 0xd5, 0xe4}, /* ID3D11VideoContext */
    {0xda, 0x26, 0xf0, 0xa7, 0xf8, 0xa5, 0x87, 0x44, 0xa5, 0x64, 0x15, 0xe3, 0x43, 0x57, 0x65, 0x1e}, /* ID3D11VideoContext1 */
    {0x4c, 0x37, 0xe7, 0xc4, 0x43, 0x62, 0x1b, 0x4d, 0xae, 0x87, 0x52, 0xb4, 0xf7, 0x40, 0xe2, 0x61}, /* ID3D11VideoContext2 */
    {0xa0, 0xfa, 0xe2, 0xa9, 0x39, 0xcb, 0x8f, 0x41, 0xa0, 0xb7, 0xd8, 0xaa, 0xd4, 0xde, 0x67, 0x2e}, /* ID3D11VideoContext3 */
    {0x51, 0x5b, 0x9c, 0x3c, 0x5d, 0x99, 0xd1, 0x48, 0x9b, 0x8d, 0xfa, 0x5c, 0xae, 0xde, 0xd6, 0x5c}, /* ID3D11VideoDecoder */
    {0xea, 0x1a, 0x93, 0xc2, 0x85, 0x2a, 0x20, 0x4f, 0x86, 0x0f, 0xfb, 0xa1, 0xfd, 0x25, 0x6e, 0x18}, /* ID3D11VideoDecoderOutputView */
    {0x5b, 0x4d, 0xec, 0x10, 0x5a, 0x97, 0x89, 0x46, 0xb9, 0xe4, 0xd0, 0xaa, 0xc3, 0x0f, 0xe3, 0x33}, /* ID3D11VideoDevice */
    {0x51, 0x1d, 0xda, 0x29, 0x21, 0x13, 0x54, 0x44, 0x80, 0x4b, 0xf5, 0xfc, 0x9f, 0x86, 0x1f, 0x0f}, /* ID3D11VideoDevice1 */
    {0x01, 0xcb, 0xc0, 0x59, 0xf0, 0x35, 0x70, 0x4a, 0x8f, 0x67, 0x87, 0x90, 0x5c, 0x90, 0x6a, 0x53}, /* ID3D11VideoDevice2 */
    {0x52, 0x06, 0x7b, 0x1d, 0x5f, 0x18, 0xc6, 0x41, 0x85, 0xce, 0x0c, 0x5b, 0xe3, 0xd4, 0xae, 0x6c}, /* ID3D11VideoProcessor */
    {0x37, 0x70, 0x62, 0x31, 0xab, 0x53, 0x00, 0x42, 0x90, 0x61, 0x05, 0xfa, 0xa9, 0xab, 0x45, 0xf9}, /* ID3D11VideoProcessorEnumerator */
    {0xf2, 0x17, 0x52, 0x46, 0x68, 0x55, 0xcf, 0x43, 0xb5, 0xb9, 0xf6, 0x1d, 0x54, 0x53, 0x1c, 0xa1}, /* ID3D11VideoProcessorEnumerator1 */
    {0x5f, 0x5a, 0xec, 0x11, 0xdc, 0x51, 0x45, 0x49, 0xab, 0x34, 0x6e, 0x8c, 0x21, 0x30, 0x0e, 0xa5}, /* ID3D11VideoProcessorInputView */
    {0x5e, 0x28, 0x48, 0xa0, 0xa9, 0x25, 0x27, 0x45, 0xbd, 0x93, 0xd6, 0x8b, 0x68, 0xc4, 0x42, 0x54}, /* ID3D11VideoProcessorOutputView */
    {0x16, 0x12, 0x9d, 0x83, 0x2e, 0xbb, 0x2b, 0x41, 0xb7, 0xf4, 0xa9, 0xdb, 0xeb, 0xe0, 0x8e, 0xd1}, /* ID3D11View */
    {0x8a, 0x0d, 0x1e, 0x5c, 0x23, 0x7c, 0xf9, 0x48, 0x8c, 0x59, 0xa9, 0x29, 0x58, 0xce, 0xff, 0x11}, /* ID3DDeviceContextState */
    {0x8b, 0xad, 0xda, 0xb2, 0xd4, 0x03, 0xbf, 0x4d, 0x95, 0xeb, 0x32, 0xab, 0x4b, 0x63, 0xd0, 0xab}, /* ID3DUserDefinedAnnotation */
    {0xe4, 0xde, 0x02, 0x61, 0x59, 0xaf, 0x09, 0x4b, 0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24}, /* ID3D12CommandAllocator */
    {0x1c, 0xd9, 0x16, 0x71, 0xe4, 0xe7, 0xce, 0x47, 0xb8, 0xc6, 0xec, 0x81, 0x68, 0xf4, 0x37, 0xe5}, /* ID3D12CommandList */
    {0xa6, 0x70, 0xc8, 0x0e, 0x7e, 0x5d, 0x22, 0x4c, 0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed}, /* ID3D12CommandQueue */
    {0x1d, 0x47, 0xfb, 0x8e, 0x6c, 0x61, 0x49, 0x4f, 0x90, 0xf7, 0x12, 0x7b, 0xb7, 0x63, 0xfa, 0x51}, /* ID3D12DescriptorHeap */
    {0xf1, 0x19, 0x98, 0x18, 0xb6, 0x1d, 0x57, 0x4b, 0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7}, /* ID3D12Device */
    {0x4b, 0xb9, 0x5d, 0x90, 0x0c, 0xa0, 0x40, 0x41, 0x9d, 0xf5, 0x2b, 0x64, 0xca, 0x9e, 0xa3, 0x57}, /* ID3D12DeviceChild */
    {0xcf, 0x3d, 0x75, 0x0a, 0xd8, 0xc4, 0x91, 0x4b, 0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76}, /* ID3D12Fence */
    {0x0f, 0x0d, 0x16, 0x5b, 0x1b, 0xac, 0x85, 0x41, 0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55}, /* ID3D12GraphicsCommandList */
    {0x8f, 0xc2, 0xfe, 0xc4, 0x66, 0x79, 0x95, 0x4e, 0x9f, 0x94, 0xf4, 0x31, 0xcb, 0x56, 0xc3, 0xb8}, /* ID3D12Object */
    {0xfb, 0x58, 0xee, 0x63, 0x68, 0x12, 0x35, 0x48, 0x86, 0xda, 0xf0, 0x08, 0xce, 0x62, 0xf0, 0xd6}, /* ID3D12Pageable */
    {0xf3, 0x30, 0x5a, 0x76, 0x24, 0xf6, 0x6f, 0x4c, 0xa8, 0x28, 0xac, 0xe9, 0x48, 0x62, 0x24, 0x45}, /* ID3D12PipelineState */
    {0xae, 0x58, 0x96, 0x0d, 0x45, 0xed, 0x9e, 0x46, 0xa6, 0x1d, 0x97, 0x0e, 0xc5, 0x83, 0xca, 0xb4}, /* ID3D12QueryHeap */
    {0xbe, 0x42, 0x64, 0x69, 0x2e, 0xa7, 0x59, 0x40, 0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad}, /* ID3D12Resource */
    {0x66, 0x6b, 0x4a, 0xc5, 0xdf, 0x72, 0xe8, 0x4e, 0x8b, 0xe5, 0xa9, 0x46, 0xa1, 0x42, 0x92, 0x14}, /* ID3D12RootSignature */
    {0xe1, 0xe7, 0x11, 0x24, 0xac, 0x12, 0xcf, 0x4c, 0xbd, 0x14, 0x97, 0x98, 0xe8, 0x53, 0x4d, 0xc0}, /* IDXGIAdapter */
    {0x61, 0x8f, 0x03, 0x29, 0x39, 0x38, 0x26, 0x46, 0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05}, /* IDXGIAdapter1 */
    {0x0a, 0xae, 0xa1, 0x0a, 0x0e, 0xfa, 0x84, 0x4b, 0x86, 0x44, 0xe0, 0x5f, 0xf8, 0xe5, 0xac, 0xb5}, /* IDXGIAdapter2 */
    {0xa4, 0x67, 0x59, 0x64, 0x92, 0x13, 0x10, 0x43, 0xa7, 0x98, 0x80, 0x53, 0xce, 0x3e, 0x93, 0xfd}, /* IDXGIAdapter3 */
    {0xd1, 0x99, 0x8d, 0x3c, 0xbf, 0x4f, 0x81, 0x41, 0xa8, 0x2c, 0xaf, 0x66, 0xbf, 0x7b, 0xd2, 0x4e}, /* IDXGIAdapter4 */
    {0x52, 0x74, 0x9e, 0x11, 0x9e, 0xde, 0xfe, 0x40, 0x88, 0x06, 0x88, 0xf9, 0x0c, 0x12, 0xb4, 0x41}, /* IDXGIDebug */
    {0x0c, 0x5f, 0xa0, 0xc5, 0xf2, 0x16, 0xdf, 0x4a, 0x9f, 0x4d, 0xa8, 0xc4, 0xd5, 0x8a, 0xc5, 0x50}, /* IDXGIDebug1 */
    {0x6b, 0x06, 0x33, 0x26, 0x14, 0x45, 0x7a, 0x4c, 0x8f, 0xd8, 0x12, 0xea, 0x98, 0x05, 0x9d, 0x18}, /* IDXGIDecodeSwapChain */
    {0xfa, 0x77, 0xec, 0x54, 0x77, 0x13, 0xe6, 0x44, 0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c}, /* IDXGIDevice */
    {0x0f, 0x97, 0xdb, 0x77, 0x76, 0x62, 0xba, 0x48, 0xba, 0x28, 0x07, 0x01, 0x43, 0xb4, 0x39, 0x2c}, /* IDXGIDevice1 */
    {0x17, 0x86, 0x00, 0x05, 0xfd, 0xfb, 0x51, 0x40, 0xa7, 0x90, 0x14, 0x48, 0x84, 0xb4, 0xf6, 0xa9}, /* IDXGIDevice2 */
    {0x6c, 0x89, 0x07, 0x60, 0x44, 0x32, 0xfd, 0x4a, 0xbf, 0x18, 0xa6, 0xd3, 0xbe, 0xda, 0x50, 0x23}, /* IDXGIDevice3 */
    {0x5f, 0xf9, 0xb4, 0x95, 0xda, 0xd8, 0xa4, 0x4c, 0x9e, 0xe6, 0x3b, 0x76, 0xd5, 0x96, 0x8a, 0x10}, /* IDXGIDevice4 */
    {0x79, 0x03, 0x3e, 0x3d, 0xde, 0xf9, 0x58, 0x4d, 0xbb, 0x6c, 0x18, 0xd6, 0x29, 0x92, 0xf1, 0xa6}, /* IDXGIDeviceSubObject */
    {0x1a, 0xbf, 0x9d, 0xea, 0x8e, 0xc8, 0x86, 0x44, 0x85, 0x4a, 0x98, 0xaa, 0x01, 0x38, 0xf3, 0x0c}, /* IDXGIDisplayControl */
    {0xec, 0x66, 0x71, 0x7b, 0xc7, 0x21, 0xae, 0x44, 0xb2, 0x1a, 0xc9, 0xae, 0x32, 0x1a, 0xe3, 0x69}, /* IDXGIFactory */
    {0x78, 0xae, 0x0a, 0x77, 0x6f, 0xf2, 0xba, 0x4d, 0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87}, /* IDXGIFactory1 */
    {0x1c, 0x3a, 0xc8, 0x50, 0x72, 0xe0, 0x48, 0x4c, 0x87, 0xb0, 0x36, 0x30, 0xfa, 0x36, 0xa6, 0xd0}, /* IDXGIFactory2 */
    {0x23, 0x38, 0x48, 0x25, 0x46, 0xcd, 0x7d, 0x4c, 0x86, 0xca, 0x47, 0xaa, 0x95, 0xb8, 0x37, 0xbd}, /* IDXGIFactory3 */
    {0x02, 0xea, 0xc6, 0x1b, 0x36, 0xef, 0x4f, 0x46, 0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a}, /* IDXGIFactory4 */
    {0xf5, 0xe1, 0x32, 0x76, 0x65, 0xee, 0xca, 0x4d, 0x87, 0xfd, 0x84, 0xcd, 0x75, 0xf8, 0x83, 0x8d}, /* IDXGIFactory5 */
    {0x4f, 0x69, 0xb6, 0xc1, 0x09, 0xff, 0xa9, 0x44, 0xb0, 0x3c, 0x77, 0x90, 0x0a, 0x0a, 0x1d, 0x17}, /* IDXGIFactory6 */
    {0xed, 0x6e, 0x96, 0xa4, 0xdb, 0x76, 0xda, 0x44, 0x84, 0xc1, 0xee, 0x9a, 0x7a, 0xfb, 0x20, 0xa8}, /* IDXGIFactory7 */
    {0xf2, 0xd1, 0xe7, 0x41, 0x91, 0xa5, 0x7b, 0x4f, 0xa2, 0xe5, 0xfa, 0x9c, 0x84, 0x3e, 0x1c, 0x12}, /* IDXGIFactoryMedia */
    {0xc7, 0x41, 0x74, 0xd6, 0x2a, 0x67, 0x6f, 0x47, 0x9e, 0x82, 0xcd, 0x55, 0xb4, 0x49, 0x49, 0xce}, /* IDXGIInfoQueue */
    {0x89, 0x12, 0x8e, 0x9d, 0xb3, 0xd7, 0x5f, 0x46, 0x81, 0x26, 0x25, 0x0e, 0x34, 0x9a, 0xf8, 0x5d}, /* IDXGIKeyedMutex */
    {0xb8, 0x2f, 0xc2, 0xae, 0xf3, 0x76, 0x39, 0x46, 0x9b, 0xe0, 0x28, 0xeb, 0x43, 0xa6, 0x7a, 0x2e}, /* IDXGIObject */
    {0xdb, 0xee, 0x02, 0xae, 0x35, 0xc7, 0x90, 0x46, 0x8d, 0x52, 0x5a, 0x8d, 0xc2, 0x02, 0x13, 0xaa}, /* IDXGIOutput */
    {0xa8, 0xde, 0xcd, 0x00, 0x9b, 0x93, 0x83, 0x4b, 0xa3, 0x40, 0xa6, 0x85, 0x22, 0x66, 0x66, 0xcc}, /* IDXGIOutput1 */
    {0xd1, 0x39, 0x5e, 0x59, 0x24, 0x27, 0x63, 0x46, 0x99, 0xb1, 0xda, 0x96, 0x9d, 0xe2, 0x83, 0x64}, /* IDXGIOutput2 */
    {0x01, 0xb3, 0x6b, 0x8a, 0x7e, 0x7e, 0xf4, 0x41, 0xa8, 0xe0, 0x5b, 0x32, 0xf7, 0xf9, 0x9b, 0x18}, /* IDXGIOutput3 */
    {0x35, 0xca, 0x7d, 0xdc, 0x96, 0x21, 0x4d, 0x41, 0x9f, 0x53, 0x61, 0x78, 0x84, 0x03, 0x2a, 0x60}, /* IDXGIOutput4 */
    {0x24, 0x74, 0xa0, 0x80, 0x52, 0xab, 0xeb, 0x42, 0x83, 0x3c, 0x0c, 0x42, 0xfd, 0x28, 0x2d, 0x98}, /* IDXGIOutput5 */
    {0xe8, 0x46, 0x83, 0x06, 0xec, 0xaa, 0x84, 0x4b, 0xad, 0xd7, 0x13, 0x7f, 0x51, 0x3f, 0x77, 0xa1}, /* IDXGIOutput6 */
    {0xc3, 0xfa, 0x1c, 0x19, 0x41, 0xa3, 0x0d, 0x47, 0xb2, 0x6e, 0xa8, 0x64, 0xf4, 0x28, 0x31, 0x9c}, /* IDXGIOutputDuplication */
    {0xb4, 0x3a, 0x5f, 0x03, 0x2e, 0x48, 0x50, 0x4e, 0xb4, 0x1f, 0x8a, 0x7f, 0x8b, 0xd8, 0x96, 0x0b}, /* IDXGIResource */
    {0x79, 0x13, 0x96, 0x30, 0x09, 0x46, 0x41, 0x4a, 0x99, 0x8e, 0x54, 0xfe, 0x56, 0x7e, 0xe0, 0xc1}, /* IDXGIResource1 */
    {0x6c, 0xb5, 0xfc, 0xca, 0xc3, 0x6a, 0x89, 0x48, 0xbf, 0x47, 0x9e, 0x23, 0xbb, 0xd2, 0x60, 0xec}, /* IDXGISurface */
    {0x92, 0x30, 0xe6, 0x4a, 0x27, 0x63, 0x1b, 0x4c, 0x80, 0xae, 0xbf, 0xe1, 0x2e, 0xa3, 0x2b, 0x86}, /* IDXGISurface1 */
    {0xdd, 0x96, 0xa4, 0xab, 0x17, 0xb6, 0xb8, 0x4c, 0xa8, 0x66, 0xbc, 0x44, 0xd7, 0xeb, 0x1f, 0xa2}, /* IDXGISurface2 */
    {0xa0, 0x36, 0x0d, 0x31, 0xe7, 0xd2, 0x0a, 0x4c, 0xaa, 0x04, 0x6a, 0x9d, 0x23, 0xb8, 0x88, 0x6a}, /* IDXGISwapChain */
    {0xf7, 0x45, 0x0a, 0x79, 0x42, 0x0d, 0x76, 0x48, 0x98, 0x3a, 0x0a, 0x55, 0xcf, 0xe6, 0xf4, 0xaa}, /* IDXGISwapChain1 */
    {0xc4, 0x2a, 0xbe, 0xa8, 0x9f, 0x19, 0x46, 0x49, 0xb3, 0x31, 0x79, 0x59, 0x9f, 0xb9, 0x8d, 0xe7}, /* IDXGISwapChain2 */
    {0xdb, 0x9b, 0xd9, 0x94, 0xf8, 0xf1, 0xb0, 0x4a, 0xb2, 0x36, 0x7d, 0xa0, 0x17, 0x0e, 0xda, 0xb1}, /* IDXGISwapChain3 */
    {0x5a, 0x5d, 0x58, 0x3d, 0x4a, 0xbd, 0x9e, 0x48, 0xb1, 0xf4, 0x3d, 0xbc, 0xb6, 0x45, 0x2f, 0xfb}, /* IDXGISwapChain4 */
    {0x0b, 0xb9, 0x95, 0xdd, 0x5f, 0xf0, 0x6a, 0x4f, 0xbd, 0x65, 0x25, 0xbf, 0xb2, 0x64, 0xbd, 0x84}, /* IDXGISwapChainMedia */
    {0x14, 0x15, 0x25, 0x9f, 0x4d, 0x9d, 0x02, 0x49, 0x9d, 0x60, 0x18, 0x98, 0x8a, 0xb7, 0xd4, 0xb5}, /* IDXGraphicsAnalysis */
};

static const int BASE[INTERFACES] = {
    -1, /* ID3DBlob */
    -1, /* ID3DDestructionNotifier */
    22, /* ID3D11Asynchronous */
    22, /* ID3D11AuthenticatedChannel */
    22, /* ID3D11BlendState */
    4, /* ID3D11BlendState1 */
    46, /* ID3D11Buffer */
    22, /* ID3D11ClassInstance */
    22, /* ID3D11ClassLinkage */
    22, /* ID3D11CommandList */
    22, /* ID3D11ComputeShader */
    2, /* ID3D11Counter */
    22, /* ID3D11CryptoSession */
    -1, /* ID3D11Debug */
    22, /* ID3D11DepthStencilState */
    76, /* ID3D11DepthStencilView */
    -1, /* ID3D11Device */
    16, /* ID3D11Device1 */
    17, /* ID3D11Device2 */
    18, /* ID3D11Device3 */
    19, /* ID3D11Device4 */
    20, /* ID3D11Device5 */
    -1, /* ID3D11DeviceChild */
    22, /* ID3D11DeviceContext */
    23, /* ID3D11DeviceContext1 */
    24, /* ID3D11DeviceContext2 */
    25, /* ID3D11DeviceContext3 */
    26, /* ID3D11DeviceContext4 */
    22, /* ID3D11DomainShader */
    22, /* ID3D11Fence */
    22, /* ID3D11GeometryShader */
    22, /* ID3D11HullShader */
    -1, /* ID3D11InfoQueue */
    22, /* ID3D11InputLayout */
    -1, /* ID3D11Multithread */
    22, /* ID3D11PixelShader */
    37, /* ID3D11Predicate */
    2, /* ID3D11Query */
    37, /* ID3D11Query1 */
    22, /* ID3D11RasterizerState */
    39, /* ID3D11RasterizerState1 */
    40, /* ID3D11RasterizerState2 */
    -1, /* ID3D11RefDefaultTrackingOptions */
    -1, /* ID3D11RefTrackingOptions */
    76, /* ID3D11RenderTargetView */
    44, /* ID3D11RenderTargetView1 */
    22, /* ID3D11Resource */
    22, /* ID3D11SamplerState */
    76, /* ID3D11ShaderResourceView */
    48, /* ID3D11ShaderResourceView1 */
    -1, /* ID3D11ShaderTrace */
    -1, /* ID3D11ShaderTraceFactory */
    -1, /* ID3D11SwitchToRef */
    46, /* ID3D11Texture1D */
    46, /* ID3D11Texture2D */
    54, /* ID3D11Texture2D1 */
    46, /* ID3D11Texture3D */
    56, /* ID3D11Texture3D1 */
    -1, /* ID3D11TracingDevice */
    76, /* ID3D11UnorderedAccessView */
    59, /* ID3D11UnorderedAccessView1 */
    22, /* ID3D11VertexShader */
    22, /* ID3D11VideoContext */
    62, /* ID3D11VideoContext1 */
    63, /* ID3D11VideoContext2 */
    64, /* ID3D11VideoContext3 */
    22, /* ID3D11VideoDecoder */
    76, /* ID3D11VideoDecoderOutputView */
    -1, /* ID3D11VideoDevice */
    68, /* ID3D11VideoDevice1 */
    69, /* ID3D11VideoDevice2 */
    22, /* ID3D11VideoProcessor */
    22, /* ID3D11VideoProcessorEnumerator */
    72, /* ID3D11VideoProcessorEnumerator1 */
    76, /* ID3D11VideoProcessorInputView */
    76, /* ID3D11VideoProcessorOutputView */
    22, /* ID3D11View */
    22, /* ID3DDeviceContextState */
    -1, /* ID3DUserDefinedAnnotation */
    88, /* ID3D12CommandAllocator */
    84, /* ID3D12CommandList */
    88, /* ID3D12CommandQueue */
    88, /* ID3D12DescriptorHeap */
    87, /* ID3D12Device */
    87, /* ID3D12DeviceChild */
    88, /* ID3D12Fence */
    80, /* ID3D12GraphicsCommandList */
    -1, /* ID3D12Object */
    84, /* ID3D12Pageable */
    88, /* ID3D12PipelineState */
    88, /* ID3D12QueryHeap */
    88, /* ID3D12Resource */
    84, /* ID3D12RootSignature */
    119, /* IDXGIAdapter */
    93, /* IDXGIAdapter1 */
    94, /* IDXGIAdapter2 */
    95, /* IDXGIAdapter3 */
    96, /* IDXGIAdapter4 */
    -1, /* IDXGIDebug */
    98, /* IDXGIDebug1 */
    -1, /* IDXGIDecodeSwapChain */
    119, /* IDXGIDevice */
    101, /* IDXGIDevice1 */
    102, /* IDXGIDevice2 */
    103, /* IDXGIDevice3 */
    104, /* IDXGIDevice4 */
    119, /* IDXGIDeviceSubObject */
    -1, /* IDXGIDisplayControl */
    119, /* IDXGIFactory */
    108, /* IDXGIFactory1 */
    109, /* IDXGIFactory2 */
    110, /* IDXGIFactory3 */
    111, /* IDXGIFactory4 */
    112, /* IDXGIFactory5 */
    113, /* IDXGIFactory6 */
    114, /* IDXGIFactory7 */
    -1, /* IDXGIFactoryMedia */
    -1, /* IDXGIInfoQueue */
    106, /* IDXGIKeyedMutex */
    -1, /* IDXGIObject */
    119, /* IDXGIOutput */
    120, /* IDXGIOutput1 */
    121, /* IDXGIOutput2 */
    122, /* IDXGIOutput3 */
    123, /* IDXGIOutput4 */
    124, /* IDXGIOutput5 */
    125, /* IDXGIOutput6 */
    119, /* IDXGIOutputDuplication */
    106, /* IDXGIResource */
    128, /* IDXGIResource1 */
    106, /* IDXGISurface */
    130, /* IDXGISurface1 */
    131, /* IDXGISurface2 */
    106, /* IDXGISwapChain */
    133, /* IDXGISwapChain1 */
    134, /* IDXGISwapChain2 */
    135, /* IDXGISwapChain3 */
    136, /* IDXGISwapChain4 */
    -1, /* IDXGISwapChainMedia */
    -1, /* IDXGraphicsAnalysis */
};

#define CASES 755
#define EXPORTS 9

/* The interface each case's entry is in. */
static const uint16_t CASE_INTERFACE[CASES ? CASES : 1] = {0, 0, 1, 1, 2, 3, 3, 3, 4, 5, 6, 7, 7, 7, 7, 8, 8, 9, 11, 12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 14, 15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20, 21, 21, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 27, 27, 29, 29, 29, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 34, 34, 34, 34, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 46, 46, 47, 48, 49, 50, 50, 50, 50, 50, 50, 50, 50, 51, 52, 52, 53, 54, 55, 56, 57, 58, 58, 59, 60, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 64, 64, 64, 64, 65, 65, 66, 66, 67, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 69, 69, 69, 69, 70, 70, 71, 71, 72, 72, 72, 72, 72, 72, 73, 74, 75, 76, 78, 78, 78, 78, 79, 80, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 82, 82, 82, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 84, 85, 85, 85, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 87, 87, 87, 87, 89, 91, 91, 91, 91, 91, 91, 91, 93, 93, 93, 94, 95, 96, 96, 96, 96, 96, 96, 97, 98, 99, 99, 99, 100, 100, 100, 100, 100, 100, 100, 100, 100, 101, 101, 101, 101, 101, 102, 102, 103, 103, 103, 104, 105, 105, 106, 107, 107, 108, 108, 108, 108, 108, 109, 109, 110, 110, 110, 110, 110, 110, 110, 110, 110, 110, 110, 111, 112, 112, 113, 114, 115, 115, 116, 116, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 117, 118, 118, 119, 119, 119, 119, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 121, 121, 121, 121, 122, 123, 124, 125, 126, 126, 127, 127, 127, 127, 127, 127, 127, 127, 128, 128, 128, 128, 129, 129, 130, 130, 130, 131, 131, 132, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 135, 135, 135, 135, 135, 135, 135, 136, 136, 136, 136, 137, 138, 138, 138, 139, 139};

/* Whether each case, and each export, takes the id of the interface it hands out. */
static const uint8_t CASE_RIID[CASES ? CASES : 1] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
static const uint8_t EXPORT_RIID[EXPORTS ? EXPORTS : 1] = {1, 1, 1, 0, 0, 1, 0, 0, 1};
/* Whether each case hands out an object of a kind its parameters do not name by id. */
static const uint8_t CASE_MAKES[CASES ? CASES : 1] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};

/* Whether each case's call asks the implementation once (else never: a getter answered from what the glue recorded,
   an exception line); every export's asks it once. */
static const uint8_t CASE_ASKS[CASES ? CASES : 1] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};

/* Whether each case, and each export, takes a description the header's ranges judge (an exception line). */
static const uint8_t CASE_CHECKED[CASES ? CASES : 1] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
static const uint8_t EXPORT_CHECKED[EXPORTS ? EXPORTS : 1] = {0, 0, 0, 0, 0, 0, 0, 1, 0};

static const uint16_t CASES_OF_0[] = {0, 1};
#define COUNT_OF_0 2
static const uint16_t CASES_OF_1[] = {2, 3};
#define COUNT_OF_1 2
static const uint16_t CASES_OF_2[] = {4, 101, 102, 103, 104};
#define COUNT_OF_2 5
static const uint16_t CASES_OF_3[] = {5, 6, 7, 101, 102, 103, 104};
#define COUNT_OF_3 7
static const uint16_t CASES_OF_4[] = {8, 101, 102, 103, 104};
#define COUNT_OF_4 5
static const uint16_t CASES_OF_5[] = {8, 9, 101, 102, 103, 104};
#define COUNT_OF_5 6
static const uint16_t CASES_OF_6[] = {10, 101, 102, 103, 104, 298, 299, 300};
#define COUNT_OF_6 8
static const uint16_t CASES_OF_7[] = {11, 12, 13, 14, 101, 102, 103, 104};
#define COUNT_OF_7 8
static const uint16_t CASES_OF_8[] = {15, 16, 101, 102, 103, 104};
#define COUNT_OF_8 6
static const uint16_t CASES_OF_9[] = {17, 101, 102, 103, 104};
#define COUNT_OF_9 5
static const uint16_t CASES_OF_10[] = {101, 102, 103, 104};
#define COUNT_OF_10 4
static const uint16_t CASES_OF_11[] = {4, 18, 101, 102, 103, 104};
#define COUNT_OF_11 6
static const uint16_t CASES_OF_12[] = {19, 20, 21, 22, 23, 101, 102, 103, 104};
#define COUNT_OF_12 9
static const uint16_t CASES_OF_13[] = {24, 25, 26, 27, 28, 29, 30, 31, 32};
#define COUNT_OF_13 9
static const uint16_t CASES_OF_14[] = {33, 101, 102, 103, 104};
#define COUNT_OF_14 5
static const uint16_t CASES_OF_15[] = {34, 101, 102, 103, 104, 439};
#define COUNT_OF_15 6
static const uint16_t CASES_OF_16[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74};
#define COUNT_OF_16 40
static const uint16_t CASES_OF_17[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81};
#define COUNT_OF_17 47
static const uint16_t CASES_OF_18[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85};
#define COUNT_OF_18 51
static const uint16_t CASES_OF_19[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96};
#define COUNT_OF_19 62
static const uint16_t CASES_OF_20[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98};
#define COUNT_OF_20 64
static const uint16_t CASES_OF_21[] = {35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100};
#define COUNT_OF_21 66
static const uint16_t CASES_OF_22[] = {101, 102, 103, 104};
#define COUNT_OF_22 4
static const uint16_t CASES_OF_23[] = {101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212};
#define COUNT_OF_23 112
static const uint16_t CASES_OF_24[] = {101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231};
#define COUNT_OF_24 131
static const uint16_t CASES_OF_25[] = {101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241};
#define COUNT_OF_25 141
static const uint16_t CASES_OF_26[] = {101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244};
#define COUNT_OF_26 144
static const uint16_t CASES_OF_27[] = {101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246};
#define COUNT_OF_27 146
static const uint16_t CASES_OF_28[] = {101, 102, 103, 104};
#define COUNT_OF_28 4
static const uint16_t CASES_OF_29[] = {101, 102, 103, 104, 247, 248, 249};
#define COUNT_OF_29 7
static const uint16_t CASES_OF_30[] = {101, 102, 103, 104};
#define COUNT_OF_30 4
static const uint16_t CASES_OF_31[] = {101, 102, 103, 104};
#define COUNT_OF_31 4
static const uint16_t CASES_OF_32[] = {250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280, 281, 282, 283, 284};
#define COUNT_OF_32 35
static const uint16_t CASES_OF_33[] = {101, 102, 103, 104};
#define COUNT_OF_33 4
static const uint16_t CASES_OF_34[] = {285, 286, 287, 288};
#define COUNT_OF_34 4
static const uint16_t CASES_OF_35[] = {101, 102, 103, 104};
#define COUNT_OF_35 4
static const uint16_t CASES_OF_36[] = {4, 101, 102, 103, 104, 289};
#define COUNT_OF_36 6
static const uint16_t CASES_OF_37[] = {4, 101, 102, 103, 104, 289};
#define COUNT_OF_37 6
static const uint16_t CASES_OF_38[] = {4, 101, 102, 103, 104, 289, 290};
#define COUNT_OF_38 7
static const uint16_t CASES_OF_39[] = {101, 102, 103, 104, 291};
#define COUNT_OF_39 5
static const uint16_t CASES_OF_40[] = {101, 102, 103, 104, 291, 292};
#define COUNT_OF_40 6
static const uint16_t CASES_OF_41[] = {101, 102, 103, 104, 291, 292, 293};
#define COUNT_OF_41 7
static const uint16_t CASES_OF_42[] = {294};
#define COUNT_OF_42 1
static const uint16_t CASES_OF_43[] = {295};
#define COUNT_OF_43 1
static const uint16_t CASES_OF_44[] = {101, 102, 103, 104, 296, 439};
#define COUNT_OF_44 6
static const uint16_t CASES_OF_45[] = {101, 102, 103, 104, 296, 297, 439};
#define COUNT_OF_45 7
static const uint16_t CASES_OF_46[] = {101, 102, 103, 104, 298, 299, 300};
#define COUNT_OF_46 7
static const uint16_t CASES_OF_47[] = {101, 102, 103, 104, 301};
#define COUNT_OF_47 5
static const uint16_t CASES_OF_48[] = {101, 102, 103, 104, 302, 439};
#define COUNT_OF_48 6
static const uint16_t CASES_OF_49[] = {101, 102, 103, 104, 302, 303, 439};
#define COUNT_OF_49 7
static const uint16_t CASES_OF_50[] = {304, 305, 306, 307, 308, 309, 310, 311};
#define COUNT_OF_50 8
static const uint16_t CASES_OF_51[] = {312};
#define COUNT_OF_51 1
static const uint16_t CASES_OF_52[] = {313, 314};
#define COUNT_OF_52 2
static const uint16_t CASES_OF_53[] = {101, 102, 103, 104, 298, 299, 300, 315};
#define COUNT_OF_53 8
static const uint16_t CASES_OF_54[] = {101, 102, 103, 104, 298, 299, 300, 316};
#define COUNT_OF_54 8
static const uint16_t CASES_OF_55[] = {101, 102, 103, 104, 298, 299, 300, 316, 317};
#define COUNT_OF_55 9
static const uint16_t CASES_OF_56[] = {101, 102, 103, 104, 298, 299, 300, 318};
#define COUNT_OF_56 8
static const uint16_t CASES_OF_57[] = {101, 102, 103, 104, 298, 299, 300, 318, 319};
#define COUNT_OF_57 9
static const uint16_t CASES_OF_58[] = {320, 321};
#define COUNT_OF_58 2
static const uint16_t CASES_OF_59[] = {101, 102, 103, 104, 322, 439};
#define COUNT_OF_59 6
static const uint16_t CASES_OF_60[] = {101, 102, 103, 104, 322, 323, 439};
#define COUNT_OF_60 7
static const uint16_t CASES_OF_61[] = {101, 102, 103, 104};
#define COUNT_OF_61 4
static const uint16_t CASES_OF_62[] = {101, 102, 103, 104, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346, 347, 348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381};
#define COUNT_OF_62 62
static const uint16_t CASES_OF_63[] = {101, 102, 103, 104, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346, 347, 348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395};
#define COUNT_OF_63 76
static const uint16_t CASES_OF_64[] = {101, 102, 103, 104, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346, 347, 348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 399};
#define COUNT_OF_64 80
static const uint16_t CASES_OF_65[] = {101, 102, 103, 104, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346, 347, 348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401};
#define COUNT_OF_65 82
static const uint16_t CASES_OF_66[] = {101, 102, 103, 104, 402, 403};
#define COUNT_OF_66 6
static const uint16_t CASES_OF_67[] = {101, 102, 103, 104, 404, 439};
#define COUNT_OF_67 6
static const uint16_t CASES_OF_68[] = {405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 420, 421};
#define COUNT_OF_68 17
static const uint16_t CASES_OF_69[] = {405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 420, 421, 422, 423, 424, 425};
#define COUNT_OF_69 21
static const uint16_t CASES_OF_70[] = {405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 420, 421, 422, 423, 424, 425, 426, 427};
#define COUNT_OF_70 23
static const uint16_t CASES_OF_71[] = {101, 102, 103, 104, 428, 429};
#define COUNT_OF_71 6
static const uint16_t CASES_OF_72[] = {101, 102, 103, 104, 430, 431, 432, 433, 434, 435};
#define COUNT_OF_72 10
static const uint16_t CASES_OF_73[] = {101, 102, 103, 104, 430, 431, 432, 433, 434, 435, 436};
#define COUNT_OF_73 11
static const uint16_t CASES_OF_74[] = {101, 102, 103, 104, 437, 439};
#define COUNT_OF_74 6
static const uint16_t CASES_OF_75[] = {101, 102, 103, 104, 438, 439};
#define COUNT_OF_75 6
static const uint16_t CASES_OF_76[] = {101, 102, 103, 104, 439};
#define COUNT_OF_76 5
static const uint16_t CASES_OF_77[] = {101, 102, 103, 104};
#define COUNT_OF_77 4
static const uint16_t CASES_OF_78[] = {440, 441, 442, 443};
#define COUNT_OF_78 4
static const uint16_t CASES_OF_79[] = {444, 497, 552, 553, 554, 555};
#define COUNT_OF_79 6
static const uint16_t CASES_OF_80[] = {445, 497, 552, 553, 554, 555};
#define COUNT_OF_80 6
static const uint16_t CASES_OF_81[] = {446, 447, 448, 449, 450, 451, 452, 453, 454, 455, 456, 497, 552, 553, 554, 555};
#define COUNT_OF_81 16
static const uint16_t CASES_OF_82[] = {457, 458, 459, 497, 552, 553, 554, 555};
#define COUNT_OF_82 8
static const uint16_t CASES_OF_83[] = {460, 461, 462, 463, 464, 465, 466, 467, 468, 469, 470, 471, 472, 473, 474, 475, 476, 477, 478, 479, 480, 481, 482, 483, 484, 485, 486, 487, 488, 489, 490, 491, 492, 493, 494, 495, 496, 552, 553, 554, 555};
#define COUNT_OF_83 41
static const uint16_t CASES_OF_84[] = {497, 552, 553, 554, 555};
#define COUNT_OF_84 5
static const uint16_t CASES_OF_85[] = {497, 498, 499, 500, 552, 553, 554, 555};
#define COUNT_OF_85 8
static const uint16_t CASES_OF_86[] = {445, 497, 501, 502, 503, 504, 505, 506, 507, 508, 509, 510, 511, 512, 513, 514, 515, 516, 517, 518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 528, 529, 530, 531, 532, 533, 534, 535, 536, 537, 538, 539, 540, 541, 542, 543, 544, 545, 546, 547, 548, 549, 550, 551, 552, 553, 554, 555};
#define COUNT_OF_86 57
static const uint16_t CASES_OF_87[] = {552, 553, 554, 555};
#define COUNT_OF_87 4
static const uint16_t CASES_OF_88[] = {497, 552, 553, 554, 555};
#define COUNT_OF_88 5
static const uint16_t CASES_OF_89[] = {497, 552, 553, 554, 555, 556};
#define COUNT_OF_89 6
static const uint16_t CASES_OF_90[] = {497, 552, 553, 554, 555};
#define COUNT_OF_90 5
static const uint16_t CASES_OF_91[] = {497, 552, 553, 554, 555, 557, 558, 559, 560, 561, 562, 563};
#define COUNT_OF_91 12
static const uint16_t CASES_OF_92[] = {497, 552, 553, 554, 555};
#define COUNT_OF_92 5
static const uint16_t CASES_OF_93[] = {564, 565, 566, 671, 672, 673, 674};
#define COUNT_OF_93 7
static const uint16_t CASES_OF_94[] = {564, 565, 566, 567, 671, 672, 673, 674};
#define COUNT_OF_94 8
static const uint16_t CASES_OF_95[] = {564, 565, 566, 567, 568, 671, 672, 673, 674};
#define COUNT_OF_95 9
static const uint16_t CASES_OF_96[] = {564, 565, 566, 567, 568, 569, 570, 571, 572, 573, 574, 671, 672, 673, 674};
#define COUNT_OF_96 15
static const uint16_t CASES_OF_97[] = {564, 565, 566, 567, 568, 569, 570, 571, 572, 573, 574, 575, 671, 672, 673, 674};
#define COUNT_OF_97 16
static const uint16_t CASES_OF_98[] = {576};
#define COUNT_OF_98 1
static const uint16_t CASES_OF_99[] = {576, 577, 578, 579};
#define COUNT_OF_99 4
static const uint16_t CASES_OF_100[] = {580, 581, 582, 583, 584, 585, 586, 587, 588};
#define COUNT_OF_100 9
static const uint16_t CASES_OF_101[] = {589, 590, 591, 592, 593, 671, 672, 673, 674};
#define COUNT_OF_101 9
static const uint16_t CASES_OF_102[] = {589, 590, 591, 592, 593, 594, 595, 671, 672, 673, 674};
#define COUNT_OF_102 11
static const uint16_t CASES_OF_103[] = {589, 590, 591, 592, 593, 594, 595, 596, 597, 598, 671, 672, 673, 674};
#define COUNT_OF_103 14
static const uint16_t CASES_OF_104[] = {589, 590, 591, 592, 593, 594, 595, 596, 597, 598, 599, 671, 672, 673, 674};
#define COUNT_OF_104 15
static const uint16_t CASES_OF_105[] = {589, 590, 591, 592, 593, 594, 595, 596, 597, 598, 599, 600, 601, 671, 672, 673, 674};
#define COUNT_OF_105 17
static const uint16_t CASES_OF_106[] = {602, 671, 672, 673, 674};
#define COUNT_OF_106 5
static const uint16_t CASES_OF_107[] = {603, 604};
#define COUNT_OF_107 2
static const uint16_t CASES_OF_108[] = {605, 606, 607, 608, 609, 671, 672, 673, 674};
#define COUNT_OF_108 9
static const uint16_t CASES_OF_109[] = {605, 606, 607, 608, 609, 610, 611, 671, 672, 673, 674};
#define COUNT_OF_109 11
static const uint16_t CASES_OF_110[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 671, 672, 673, 674};
#define COUNT_OF_110 22
static const uint16_t CASES_OF_111[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 671, 672, 673, 674};
#define COUNT_OF_111 23
static const uint16_t CASES_OF_112[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 671, 672, 673, 674};
#define COUNT_OF_112 25
static const uint16_t CASES_OF_113[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 626, 671, 672, 673, 674};
#define COUNT_OF_113 26
static const uint16_t CASES_OF_114[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 626, 627, 671, 672, 673, 674};
#define COUNT_OF_114 27
static const uint16_t CASES_OF_115[] = {605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 626, 627, 628, 629, 671, 672, 673, 674};
#define COUNT_OF_115 29
static const uint16_t CASES_OF_116[] = {630, 631};
#define COUNT_OF_116 2
static const uint16_t CASES_OF_117[] = {632, 633, 634, 635, 636, 637, 638, 639, 640, 641, 642, 643, 644, 645, 646, 647, 648, 649, 650, 651, 652, 653, 654, 655, 656, 657, 658, 659, 660, 661, 662, 663, 664, 665, 666, 667, 668};
#define COUNT_OF_117 37
static const uint16_t CASES_OF_118[] = {602, 669, 670, 671, 672, 673, 674};
#define COUNT_OF_118 7
static const uint16_t CASES_OF_119[] = {671, 672, 673, 674};
#define COUNT_OF_119 4
static const uint16_t CASES_OF_120[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686};
#define COUNT_OF_120 16
static const uint16_t CASES_OF_121[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690};
#define COUNT_OF_121 20
static const uint16_t CASES_OF_122[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691};
#define COUNT_OF_122 21
static const uint16_t CASES_OF_123[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 692};
#define COUNT_OF_123 22
static const uint16_t CASES_OF_124[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 692, 693};
#define COUNT_OF_124 23
static const uint16_t CASES_OF_125[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 692, 693, 694};
#define COUNT_OF_125 24
static const uint16_t CASES_OF_126[] = {671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 692, 693, 694, 695, 696};
#define COUNT_OF_126 26
static const uint16_t CASES_OF_127[] = {671, 672, 673, 674, 697, 698, 699, 700, 701, 702, 703, 704};
#define COUNT_OF_127 12
static const uint16_t CASES_OF_128[] = {602, 671, 672, 673, 674, 705, 706, 707, 708};
#define COUNT_OF_128 9
static const uint16_t CASES_OF_129[] = {602, 671, 672, 673, 674, 705, 706, 707, 708, 709, 710};
#define COUNT_OF_129 11
static const uint16_t CASES_OF_130[] = {602, 671, 672, 673, 674, 711, 712, 713};
#define COUNT_OF_130 8
static const uint16_t CASES_OF_131[] = {602, 671, 672, 673, 674, 711, 712, 713, 714, 715};
#define COUNT_OF_131 10
static const uint16_t CASES_OF_132[] = {602, 671, 672, 673, 674, 711, 712, 713, 714, 715, 716};
#define COUNT_OF_132 11
static const uint16_t CASES_OF_133[] = {602, 671, 672, 673, 674, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726};
#define COUNT_OF_133 15
static const uint16_t CASES_OF_134[] = {602, 671, 672, 673, 674, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726, 727, 728, 729, 730, 731, 732, 733, 734, 735, 736, 737};
#define COUNT_OF_134 26
static const uint16_t CASES_OF_135[] = {602, 671, 672, 673, 674, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726, 727, 728, 729, 730, 731, 732, 733, 734, 735, 736, 737, 738, 739, 740, 741, 742, 743, 744};
#define COUNT_OF_135 33
static const uint16_t CASES_OF_136[] = {602, 671, 672, 673, 674, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726, 727, 728, 729, 730, 731, 732, 733, 734, 735, 736, 737, 738, 739, 740, 741, 742, 743, 744, 745, 746, 747, 748};
#define COUNT_OF_136 37
static const uint16_t CASES_OF_137[] = {602, 671, 672, 673, 674, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726, 727, 728, 729, 730, 731, 732, 733, 734, 735, 736, 737, 738, 739, 740, 741, 742, 743, 744, 745, 746, 747, 748, 749};
#define COUNT_OF_137 38
static const uint16_t CASES_OF_138[] = {750, 751, 752};
#define COUNT_OF_138 3
static const uint16_t CASES_OF_139[] = {753, 754};
#define COUNT_OF_139 2
static const uint16_t *const CASES_OF[INTERFACES] = {CASES_OF_0, CASES_OF_1, CASES_OF_2, CASES_OF_3, CASES_OF_4, CASES_OF_5, CASES_OF_6, CASES_OF_7, CASES_OF_8, CASES_OF_9, CASES_OF_10, CASES_OF_11, CASES_OF_12, CASES_OF_13, CASES_OF_14, CASES_OF_15, CASES_OF_16, CASES_OF_17, CASES_OF_18, CASES_OF_19, CASES_OF_20, CASES_OF_21, CASES_OF_22, CASES_OF_23, CASES_OF_24, CASES_OF_25, CASES_OF_26, CASES_OF_27, CASES_OF_28, CASES_OF_29, CASES_OF_30, CASES_OF_31, CASES_OF_32, CASES_OF_33, CASES_OF_34, CASES_OF_35, CASES_OF_36, CASES_OF_37, CASES_OF_38, CASES_OF_39, CASES_OF_40, CASES_OF_41, CASES_OF_42, CASES_OF_43, CASES_OF_44, CASES_OF_45, CASES_OF_46, CASES_OF_47, CASES_OF_48, CASES_OF_49, CASES_OF_50, CASES_OF_51, CASES_OF_52, CASES_OF_53, CASES_OF_54, CASES_OF_55, CASES_OF_56, CASES_OF_57, CASES_OF_58, CASES_OF_59, CASES_OF_60, CASES_OF_61, CASES_OF_62, CASES_OF_63, CASES_OF_64, CASES_OF_65, CASES_OF_66, CASES_OF_67, CASES_OF_68, CASES_OF_69, CASES_OF_70, CASES_OF_71, CASES_OF_72, CASES_OF_73, CASES_OF_74, CASES_OF_75, CASES_OF_76, CASES_OF_77, CASES_OF_78, CASES_OF_79, CASES_OF_80, CASES_OF_81, CASES_OF_82, CASES_OF_83, CASES_OF_84, CASES_OF_85, CASES_OF_86, CASES_OF_87, CASES_OF_88, CASES_OF_89, CASES_OF_90, CASES_OF_91, CASES_OF_92, CASES_OF_93, CASES_OF_94, CASES_OF_95, CASES_OF_96, CASES_OF_97, CASES_OF_98, CASES_OF_99, CASES_OF_100, CASES_OF_101, CASES_OF_102, CASES_OF_103, CASES_OF_104, CASES_OF_105, CASES_OF_106, CASES_OF_107, CASES_OF_108, CASES_OF_109, CASES_OF_110, CASES_OF_111, CASES_OF_112, CASES_OF_113, CASES_OF_114, CASES_OF_115, CASES_OF_116, CASES_OF_117, CASES_OF_118, CASES_OF_119, CASES_OF_120, CASES_OF_121, CASES_OF_122, CASES_OF_123, CASES_OF_124, CASES_OF_125, CASES_OF_126, CASES_OF_127, CASES_OF_128, CASES_OF_129, CASES_OF_130, CASES_OF_131, CASES_OF_132, CASES_OF_133, CASES_OF_134, CASES_OF_135, CASES_OF_136, CASES_OF_137, CASES_OF_138, CASES_OF_139};
static const uint32_t CASE_COUNT[INTERFACES] = {COUNT_OF_0, COUNT_OF_1, COUNT_OF_2, COUNT_OF_3, COUNT_OF_4, COUNT_OF_5, COUNT_OF_6, COUNT_OF_7, COUNT_OF_8, COUNT_OF_9, COUNT_OF_10, COUNT_OF_11, COUNT_OF_12, COUNT_OF_13, COUNT_OF_14, COUNT_OF_15, COUNT_OF_16, COUNT_OF_17, COUNT_OF_18, COUNT_OF_19, COUNT_OF_20, COUNT_OF_21, COUNT_OF_22, COUNT_OF_23, COUNT_OF_24, COUNT_OF_25, COUNT_OF_26, COUNT_OF_27, COUNT_OF_28, COUNT_OF_29, COUNT_OF_30, COUNT_OF_31, COUNT_OF_32, COUNT_OF_33, COUNT_OF_34, COUNT_OF_35, COUNT_OF_36, COUNT_OF_37, COUNT_OF_38, COUNT_OF_39, COUNT_OF_40, COUNT_OF_41, COUNT_OF_42, COUNT_OF_43, COUNT_OF_44, COUNT_OF_45, COUNT_OF_46, COUNT_OF_47, COUNT_OF_48, COUNT_OF_49, COUNT_OF_50, COUNT_OF_51, COUNT_OF_52, COUNT_OF_53, COUNT_OF_54, COUNT_OF_55, COUNT_OF_56, COUNT_OF_57, COUNT_OF_58, COUNT_OF_59, COUNT_OF_60, COUNT_OF_61, COUNT_OF_62, COUNT_OF_63, COUNT_OF_64, COUNT_OF_65, COUNT_OF_66, COUNT_OF_67, COUNT_OF_68, COUNT_OF_69, COUNT_OF_70, COUNT_OF_71, COUNT_OF_72, COUNT_OF_73, COUNT_OF_74, COUNT_OF_75, COUNT_OF_76, COUNT_OF_77, COUNT_OF_78, COUNT_OF_79, COUNT_OF_80, COUNT_OF_81, COUNT_OF_82, COUNT_OF_83, COUNT_OF_84, COUNT_OF_85, COUNT_OF_86, COUNT_OF_87, COUNT_OF_88, COUNT_OF_89, COUNT_OF_90, COUNT_OF_91, COUNT_OF_92, COUNT_OF_93, COUNT_OF_94, COUNT_OF_95, COUNT_OF_96, COUNT_OF_97, COUNT_OF_98, COUNT_OF_99, COUNT_OF_100, COUNT_OF_101, COUNT_OF_102, COUNT_OF_103, COUNT_OF_104, COUNT_OF_105, COUNT_OF_106, COUNT_OF_107, COUNT_OF_108, COUNT_OF_109, COUNT_OF_110, COUNT_OF_111, COUNT_OF_112, COUNT_OF_113, COUNT_OF_114, COUNT_OF_115, COUNT_OF_116, COUNT_OF_117, COUNT_OF_118, COUNT_OF_119, COUNT_OF_120, COUNT_OF_121, COUNT_OF_122, COUNT_OF_123, COUNT_OF_124, COUNT_OF_125, COUNT_OF_126, COUNT_OF_127, COUNT_OF_128, COUNT_OF_129, COUNT_OF_130, COUNT_OF_131, COUNT_OF_132, COUNT_OF_133, COUNT_OF_134, COUNT_OF_135, COUNT_OF_136, COUNT_OF_137, COUNT_OF_138, COUNT_OF_139};

/* Each case's out-pointers, by parameter position (bit n: parameter n). */
static const uint32_t CASE_OUTS[CASES ? CASES : 1] = {0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x2u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x0u, 0x0u, 0x4u, 0x20u, 0x0u, 0x1u, 0x1u, 0x1u, 0x1u, 0x2u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x0u, 0x0u, 0x1u, 0x1u, 0x4u, 0x4u, 0x4u, 0x4u, 0x4u, 0x4u, 0x4u, 0x4u, 0x10u, 0x8u, 0x8u, 0x100u, 0x8u, 0x8u, 0x8u, 0x8u, 0x1u, 0x2u, 0x2u, 0x2u, 0x2u, 0x2u, 0x2u, 0x2u, 0x2u, 0x4u, 0x2u, 0x4u, 0x1u, 0x0u, 0x2u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x0u, 0x1u, 0x2u, 0x2u, 0x2u, 0x60u, 0x4u, 0x8u, 0x1u, 0x2u, 0x0u, 0x8u, 0x0u, 0x0u, 0x2u, 0x4u, 0x4u, 0x4u, 0x2u, 0x1u, 0x2u, 0x0u, 0x0u, 0x2u, 0x0u, 0x4u, 0x8u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x10u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x2u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x4u, 0x4u, 0x0u, 0x4u, 0x0u, 0x4u, 0x1u, 0x1cu, 0x7u, 0x4u, 0x0u, 0x1u, 0x4u, 0x4u, 0x3u, 0x4u, 0x4u, 0x6u, 0x26u, 0x7u, 0x3u, 0x2u, 0x1u, 0x3u, 0x3u, 0x4u, 0x0u, 0x4u, 0x4u, 0x4u, 0x0u, 0x4u, 0x4u, 0x4u, 0x4u, 0x0u, 0x4u, 0x4u, 0x0u, 0x0u, 0x0u, 0x0u, 0x2u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1cu, 0x1cu, 0x1cu, 0x1cu, 0x1cu, 0x1cu, 0x2u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x0u, 0x0u, 0x1u, 0x1u, 0x1u, 0x0u, 0x0u, 0x1u, 0x1u, 0x1u, 0x1u, 0x0u, 0x1u, 0x0u, 0x2u, 0x2u, 0xcu, 0xcu, 0x4u, 0x0u, 0x0u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x0u, 0x0u, 0x1u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x6u, 0x6u, 0x2u, 0x6u, 0x6u, 0x2u, 0x8u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x4u, 0x4u, 0x1cu, 0xcu, 0xcu, 0xcu, 0x8u, 0x1cu, 0x1cu, 0xfcu, 0x4u, 0x18u, 0x10u, 0x0u, 0x4u, 0x10u, 0x80u, 0x4u, 0x0u, 0x4u, 0x4u, 0x10u, 0x8u, 0x0u, 0xcu, 0x0u, 0x8u, 0x2u, 0x0u, 0x0u, 0x0u, 0x0u, 0x2u, 0x2u, 0x0u, 0x0u, 0x4u, 0x1cu, 0x40u, 0x0u, 0xau, 0x0u, 0x14u, 0x0u, 0x0u, 0x3u, 0x1u, 0x1u, 0x4u, 0x4u, 0x2u, 0x8u, 0x4u, 0x8u, 0x8u, 0x2u, 0x0u, 0x2u, 0x4u, 0x2u, 0x4u, 0x4u, 0x8u, 0x0u, 0x0u, 0x18u, 0x40u, 0x60u, 0x10u, 0x2u, 0x8u, 0x1u, 0x1u, 0x1u, 0x2u, 0x1u, 0x2u, 0x4u, 0x2u, 0x10u, 0x1u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x0u, 0x0u, 0x4u, 0x4u, 0x4u, 0x4u, 0x20u, 0x0u, 0x4u, 0x0u, 0x10u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x40u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x8u, 0x0u, 0xf0u, 0x4u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x2u, 0x1u, 0x2u, 0x1u, 0x1u, 0x2u, 0x0u, 0x4u, 0x0u, 0x2u, 0x0u, 0x1u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x1u, 0x1u, 0x3u, 0x0u, 0x0u, 0x1u, 0x10u, 0x0u, 0x0u, 0x1u, 0x0u, 0x1u, 0x0u, 0x4u, 0x0u, 0x0u, 0x0u, 0x4u, 0x2u, 0x0u, 0x0u, 0x2u, 0x0u, 0x1u, 0x4u, 0x2u, 0x2u, 0x0u, 0x0u, 0x20u, 0x10u, 0x2u, 0x4u, 0x2u, 0x0u, 0x4u, 0x2u, 0x0u, 0x8u, 0x0u, 0x0u, 0x2u, 0x2u, 0x8u, 0x2u, 0x0u, 0x10u, 0x20u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x0u, 0x2u, 0x1u, 0xcu, 0x2u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x1u, 0x0u, 0x0u, 0x1u, 0xcu, 0x2u, 0x0u, 0x2u, 0x0u, 0x4u, 0x8u, 0x10u, 0x1u, 0x1u, 0x1u, 0x6u, 0x6u, 0x6u, 0xeu, 0x0u, 0x0u, 0x0u, 0x1u, 0x1u, 0x0u, 0x1u, 0x2u, 0x0u, 0x1u, 0x0u, 0x0u, 0x2u, 0x0u, 0x6u, 0x0u, 0x4u, 0x0u, 0x3u, 0x1u, 0x0u, 0x0u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x1u, 0x2u, 0x0u, 0x0u, 0x1u, 0x0u, 0x1u, 0x0u, 0x1u, 0x0u, 0x3u, 0x0u, 0x1u, 0x0u, 0x0u, 0x1u, 0x0u, 0x2u, 0x0u, 0x0u, 0x0u, 0x1u, 0x0u, 0x6u, 0x0u, 0x0u};

/* Each export's out-pointers, by parameter position. */
static const uint32_t EXPORT_OUTS[EXPORTS ? EXPORTS : 1] = {0x2u, 0x2u, 0x4u, 0x0u, 0x0u, 0x4u, 0x380u, 0xf00u, 0x8u};

/* Each answer the serving glue gives itself of an object it made (a heap's starts, a buffer's address): the case that
   makes the object, the case that answers, the interface asked for, and the first word of the object's description (a
   heap's type, a resource's dimension). */
#define MADE_ANSWERS 5
static const uint16_t MADE_ANSWER[MADE_ANSWERS ? MADE_ANSWERS : 1][4] = {{480, 560, 91, 1}, {467, 458, 82, 0}, {467, 458, 82, 2}, {467, 458, 82, 3}, {467, 459, 82, 0}};


struct State {
    uint64_t rng;
    void *held[INTERFACES][POOL];
    uint32_t count[INTERFACES];
    void *stale[STALE];
    uint32_t stale_at;
    uint64_t counted[COUNTED];
    /* How many times each case (then each export) was called on its own object. */
    uint64_t reached[CASES + EXPORTS + 1];
    /* While sweeping: `this` is always the object whose table is used, and an interface id asked is this one's
       (when not negative). */
    int exact;
    int forced_riid;
    /* The first word of each structure passed in, by `ask_answers_of_made`; negative for one of the caller's choosing. */
    int32_t first_word;
    /* While sweeping the out-pointers: the parameter passed as null (none when negative), and whether the last call
       succeeded. */
    int null_out;
    int last_ok;
    /* While set, every choice is one a well-behaved caller makes: no null pointer where the call needs one, no object
       of another kind, a released one or an address that is no object, counts of 0 or 1 and small values. */
    int polite;
    /* While set, a description the header's ranges judge is passed as zeros (the checked sweep). */
    int zero_checked;
    /* While set, every interface id is passed null (the null id sweep); set by a call that reached its answer then. */
    int null_riid, riid_seen;
    /* How many calls of the implementation's methods were made on this thread so far (Rust's, from the hostile
       implementations' own counts). */
    uint64_t (*asked)(void);
    /* Per case, then per export: bit n (n < 32) set when a call with out-pointer n null succeeded, having asked the
       implementation exactly as often as the case asks it where a null one is answered by handing out nothing (once, or
       never for a getter answered from what the glue recorded); bit 32 when the case was called with its checked
       description zeroed. */
    uint64_t answered[CASES + EXPORTS + 1];
    /* The heaps' starts the serving glue answered (the descriptor line), the newest last, of which a descriptor is made. */
    uint64_t starts[16];
    uint32_t starts_count, starts_at;
    /* The buffers' GPU addresses the serving glue answered (the GPU address line), the newest last, of which an address is
       made. */
    uint64_t addresses[16];
    uint32_t addresses_count, addresses_at;
    /* The comparing sweep (`compare_outs`): `keep_mode` 1 while a call with every out given keeps the fixed outs it wrote,
       2 while a call with one out null is compared with them; how many outs the call compared and found different; and,
       per case then per export, bit n set when a call with out-pointer n null wrote every other fixed out as given. */
    int compare_outs, keep_mode;
    uint8_t kept[32][256];
    uint32_t kept_size[32], kept_valid, compared_now, dropped_now;
    uint64_t compared[CASES + EXPORTS + 1], dropped[CASES + EXPORTS + 1];
    /* The limit sweep (`hostile_c_limits`): while `limit_on`, the call's pick numbered `limit_pick` (its counts and texts
       in the order the case draws them, `picks` so far) is `limit_count`, every other count 0 or 1 and every text short;
       every array is allocated whole, past the glue's limit too, and every element of it made as within the limit. */
    int limit_on, limit_pick, picks;
    uint64_t limit_count, limit_address, limit_descriptor;
};

/* How many elements of an array of `n` the caller makes: all, within the glue's limit `most` or in the limit sweep; else
   one element's memory only (which the glue must refuse before reading). */
#define ROOM(s, n, most) ((s)->limit_on || (n) <= (most) ? (n) : 1)

/* The self-test's stand-in entries (SELF_CASES), numbered past every case and export, and the count of the calls they ask
   their implementation, which the self-test reads as the sweeps read the implementations'. */
#define SELF_HONEST (CASES + EXPORTS + 1)
#define SELF_SKIPS (CASES + EXPORTS + 2)
#define SELF_FAILS (CASES + EXPORTS + 3)
#define SELF_ZEROES (CASES + EXPORTS + 4)
#define SELF_ODD (CASES + EXPORTS + 5)
#define SELF_ALONE (CASES + EXPORTS + 6)
#define SELF_LATE (CASES + EXPORTS + 7)
static uint64_t SELF_ASKED;
static uint64_t self_asked(void) { return SELF_ASKED; }

/* A fixed out a call wrote: kept (keep_mode 1), or compared with the one kept (keep_mode 2), but the out passed null. */
static void note_out(State *s, int position, const uint8_t *bytes, uint64_t size) {
    /* (The out passed null has no bytes: it is never compared.) */
    if (!bytes || position >= 32 || size > sizeof s->kept[0]) return;
    if (s->keep_mode == 1) {
        memcpy(s->kept[position], bytes, size);
        s->kept_size[position] = (uint32_t)size;
        s->kept_valid |= 1u << position;
        return;
    }
    if (!(s->kept_valid >> position & 1) || s->kept_size[position] != size) return;
    s->counted[OUTS_COMPARED]++;
    s->compared_now++;
    if (memcmp(s->kept[position], bytes, size) != 0) {
        s->counted[OUTS_DROPPED]++;
        s->dropped_now++;
    }
}

static uint64_t next(State *s) {
    uint64_t z = (s->rng += 0x9e3779b97f4a7c15ull);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
    return z ^ (z >> 31);
}

static uint64_t below(State *s, uint64_t bound) { return bound ? next(s) % bound : 0; }

static int is_a(int have, int want) {
    for (int at = have; at >= 0; at = BASE[at]) if (at == want) return 1;
    return 0;
}

static uint64_t pick_value(State *s) {
    if (s->polite) return below(s, 2) ? 0 : below(s, 4);
    static const uint64_t EDGES[] = {0, 1, 2, 3, 4, 7, 8, 16, 0x7f, 0x80, 0xff, 0x100, 0xffff, 0x10000, 0x7fffffff, 0x80000000u, 0xffffffffu, 0x100000000ull, 0x7fffffffffffffffull, 0xffffffffffffffffull};
    switch (below(s, 4)) {
    case 0: return EDGES[below(s, sizeof EDGES / sizeof EDGES[0])];
    case 1: return below(s, 16);
    case 2: return below(s, 1024);
    default: return next(s);
    }
}

/* The descriptor line: a start the serving glue answered, kept for descriptors to come; every other value, none. */
static void remember_start(State *s, uint64_t start) {
    if (!start) return;
    s->counted[STARTS_ANSWERED]++;
    s->starts[s->starts_at] = start;
    s->starts_at = (s->starts_at + 1) % 16;
    if (s->starts_count < 16) s->starts_count++;
}

/* A descriptor's address of C's choosing: mostly one of a heap the serving glue answered a start for (a live one, or one
   released since: stale), at a small index; else null, between two descriptors, in the next heap's span, below every
   heap, or random. */
static uint64_t pick_descriptor(State *s) {
    s->counted[DESCRIPTORS_PASSED]++;
    if (s->limit_on) return s->limit_descriptor;
    uint64_t start = s->starts_count ? s->starts[below(s, s->starts_count)] : (1ull << 44);
    if (s->polite || below(s, 2)) return start + 32 * below(s, 3);
    switch (below(s, 6)) {
    case 0: return 0;
    case 1: return start + 1 + below(s, 31);
    case 2: return start + (1ull << 32);
    case 3: return start - 32;
    case 4: return start + 32 * pick_value(s);
    default: return next(s);
    }
}

static void remember_address(State *s, uint64_t address) {
    if (!address) return;
    s->counted[ADDRESSES_ANSWERED]++;
    s->addresses[s->addresses_at] = address;
    s->addresses_at = (s->addresses_at + 1) % 16;
    if (s->addresses_count < 16) s->addresses_count++;
}

/* A GPU address of C's choosing: mostly one of a buffer the serving glue answered an address for (a live one, or one
   released since: stale), at a small offset; else null, just below a buffer, far past its start, or random. */
static uint64_t pick_address(State *s) {
    s->counted[ADDRESSES_PASSED]++;
    if (s->limit_on) return s->limit_address;
    uint64_t start = s->addresses_count ? s->addresses[below(s, s->addresses_count)] : (1ull << 32);
    if (s->polite || below(s, 2)) return start + 16 * below(s, 4);
    switch (below(s, 5)) {
    case 0: return 0;
    case 1: return start - 1;
    case 2: return start + (1ull << 16);
    case 3: return start + pick_value(s);
    default: return next(s);
    }
}

static GuidAbi pick_guid(State *s) {
    GuidAbi guid;
    uint64_t words[2] = {next(s), next(s)};
    memcpy(&guid, words, sizeof guid);
    return guid;
}

static double pick_float(State *s) {
    static const double EDGES[] = {0.0, -0.0, 1.0, -1.0, 0.5, 1e30, -1e30, 1e-30};
    if (below(s, 2)) return EDGES[below(s, sizeof EDGES / sizeof EDGES[0])];
    uint32_t bits = (uint32_t)next(s);
    float value;
    memcpy(&value, &bits, sizeof value);
    return value;
}

/* A count of C's choosing: mostly small, sometimes at the glue's limit `most`, past it, or all ones. */
static uint64_t pick_count_most(State *s, uint64_t most) {
    if (s->limit_on) return s->picks++ == s->limit_pick ? s->limit_count : below(s, 2);
    if (s->polite) return below(s, 2);
    uint64_t roll = below(s, 1024);
    if (roll == 0) { s->counted[BIG_COUNTS]++; return most; }
    if (roll <= 8) { s->counted[PAST_LIMIT]++; return most + 1 + below(s, 1000); }
    if (roll <= 16) { s->counted[PAST_LIMIT]++; return 0xffffffffu; }
    if (roll < 64) return 0;
    if (roll < 256) return below(s, 300);
    return below(s, 9);
}

/* Words of small values, which a description's ranges let through now and then. */
static void small_words(State *s, uint8_t *bytes, uint64_t length) {
    for (uint64_t at = 0; at < length; at += 4) {
        uint32_t word = (uint32_t)(below(s, 3) ? 1 + below(s, 4) : below(s, 64));
        memcpy(bytes + at, &word, length - at < 4 ? length - at : 4);
    }
}

/* Zero bytes of a description (the checked sweep). */
static uint8_t *zeroed(State *s, uint64_t size) {
    (void)s;
    return calloc(1, size ? size : 1);
}

static void fill(State *s, uint8_t *bytes, uint64_t length) {
    if (!bytes) return;
    if (length > 4096) {
        memset(bytes, (int)below(s, 256), length);
        return;
    }
    for (uint64_t at = 0; at < length; at += 8) {
        uint64_t word = next(s);
        memcpy(bytes + at, &word, length - at < 8 ? length - at : 8);
    }
}

/* A count of C's choosing against the glue's limit on elements. */
static uint64_t pick_count(State *s) { return pick_count_most(s, MOST); }

/* `count` elements of `size` bytes at exactly that size, or one element's memory past the glue's limit `most` (which the
   glue must refuse before reading), or null now and then. */
static uint8_t *elements_most(State *s, uint64_t count, uint64_t size, uint64_t most) {
    if (s->polite) {
        uint64_t length = ROOM(s, count, most) * size;
        uint8_t *bytes = malloc(length ? length : 1);
        if (bytes) small_words(s, bytes, length);
        return bytes;
    }
    if (below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = (count > most ? 1 : count) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) fill(s, bytes, length);
    return bytes;
}

/* The same against the glue's limit on elements. */
static uint8_t *elements(State *s, uint64_t count, uint64_t size) { return elements_most(s, count, size, MOST); }

/* Bytes the callee writes: exactly `count` of them, or null now and then and past a mebibyte. */
static uint8_t *out_bytes(State *s, uint64_t count) {
    if (count > (1u << 20) || (!s->polite && below(s, 32) == 0)) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(count ? count : 1);
    if (bytes) memset(bytes, 0xa5, count);
    return bytes;
}

/* Elements the callee writes: exactly `count` of them, or one element's memory past the glue's limit (which the glue
   must refuse before writing), or null now and then. */
static uint8_t *out_elements(State *s, uint64_t count, uint64_t size) {
    if (!s->polite && below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = ROOM(s, count, MOST) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) memset(bytes, 0xa5, length);
    return bytes;
}

/* A count by pointer: the room `count` (cut to 32 bits), or null now and then. */
static uint32_t *count_cell(State *s, uint64_t count) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint32_t *cell = malloc(sizeof(uint32_t));
    if (cell) *cell = (uint32_t)count;
    return cell;
}

/* Whether all `size` bytes at `bytes` are zero. */
static int all_zero(const uint8_t *bytes, uint64_t size) {
    for (uint64_t i = 0; i < size; i++) if (bytes[i]) return 0;
    return 1;
}

static uint8_t *out_bytes_fixed(State *s, uint64_t size) {
    /* (The comparing sweep's pair of calls writes every out but the one passed null, so that each is compared.) */
    if (!s->polite && !s->keep_mode && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes) memset(bytes, 0xa5, size);
    return bytes;
}

/* A structure in: zeros, words of small values (which a description's ranges let through now and then), or random; words of
   small values after the first word asked for, where one is (`ask_answers_of_made`). */
static uint8_t *maybe_bytes(State *s, uint64_t size) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes && s->first_word >= 0) {
        small_words(s, bytes, size);
        memcpy(bytes, &s->first_word, sizeof s->first_word);
        return bytes;
    }
    if (bytes) {
        switch (s->polite ? below(s, 2) : below(s, 4)) {
        case 0: memset(bytes, 0, size); break;
        case 1: small_words(s, bytes, size); break;
        default: fill(s, bytes, size); break;
        }
    }
    return bytes;
}

/* A text of `unit`-byte units ending at a zero unit, of a length of C's choosing (some long), or null now and then. */
static uint8_t *pick_text(State *s, uint64_t unit) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t units = s->limit_on ? (s->picks++ == s->limit_pick ? s->limit_count : below(s, 40)) : below(s, 8) == 0 ? below(s, 70000) : below(s, 40);
    uint8_t *bytes = malloc((units + 1) * unit);
    if (!bytes) return NULL;
    for (uint64_t at = 0; at < units * unit; at++) bytes[at] = (uint8_t)(1 + below(s, 255));
    memset(bytes + units * unit, 0, unit);
    return bytes;
}

/* A text past the glue's limit of 65,536 units (a range designator, which GCC and Clang take). */
static const char LONG_TEXT[70001] = { [0 ... 69999] = 'A' };

/* Writes at `at` the address of a text of ours inside a structure: short, empty, past the glue's limit, or null now and
   then; never the address random bytes would make. */
static void put_text(State *s, uint8_t *at) {
    static const char *const TEXTS[] = { "POSITION", "TEXCOORD", "SV_Position", "", "COLOR" };
    const char *text;
    if (s->limit_on) text = TEXTS[below(s, 3)];
    else if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; text = NULL; }
    else if (below(s, 16) == 0) text = LONG_TEXT;
    else text = TEXTS[below(s, sizeof TEXTS / sizeof TEXTS[0])];
    memcpy(at, &text, sizeof text);
}

static uint8_t *pick_riid(State *s, int *interface) {
    if (s->null_riid) return NULL;
    if (s->forced_riid >= 0) {
        uint8_t *forced = malloc(16);
        if (forced) { memcpy(forced, IIDS[s->forced_riid], 16); *interface = s->forced_riid; }
        return forced;
    }
    if (!s->polite && below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(16);
    if (!bytes) return NULL;
    if (!s->polite && below(s, 8) == 0) { fill(s, bytes, 16); return bytes; }
    int at = (int)below(s, INTERFACES);
    memcpy(bytes, IIDS[at], 16);
    *interface = at;
    return bytes;
}

static void *any_held(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (s->count[at]) return s->held[at][below(s, s->count[at])];
    }
    return NULL;
}

/* An object parameter: one of ours (any kind), null, a released one, an address that is no object, or (`foreign`) the
   caller's own COM object. Without `foreign`, only what a COM call may be made on. */
static void *pick_object(State *s, int any_address) {
    if (s->polite) return any_held(s);
    switch (below(s, 16)) {
    case 0: s->counted[NULL_POINTERS]++; return NULL;
    case 1: { void *stale = s->stale[below(s, STALE)]; if (stale) return stale; break; }
    case 2: if (any_address) return (void *)(uintptr_t)((next(s) & 0x00007ffffffffff8ull) | 0x1000); break;
    case 3: return &FOREIGN;
    default: break;
    }
    return any_held(s);
}

/* While sweeping the out-pointers: a held object of the kind a parameter names (or of a kind deriving from it), else
   any object parameter. */
static void *held_kind(State *s, int interface) {
    if (interface >= 0)
        for (uint64_t at = 0; at < INTERFACES; at++)
            if (s->count[at] && is_a((int)at, interface)) return s->held[at][below(s, s->count[at])];
    return pick_object(s, 1);
}

/* While the caller is polite: a held object of the kind a parameter names (or of a kind deriving from it), else null
   for an optional parameter and any held object for a required one. */
static void *held_kind_polite(State *s, int interface, int optional) {
    if (interface >= 0)
        for (uint64_t at = 0; at < INTERFACES; at++)
            if (s->count[at] && is_a((int)at, interface)) return s->held[at][below(s, s->count[at])];
    return optional ? NULL : any_held(s);
}

/* A held object and the interface it was obtained as. */
static void *held_as(State *s, int *interface) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (s->count[at]) { *interface = (int)at; return s->held[at][below(s, s->count[at])]; }
    }
    return NULL;
}

/* `this`: mostly the object whose table is used, else null, a released object, an object of any kind, or an address
   that is no object (the glue finds its objects by address, never reading one it does not know). */
static void *pick_this(State *s, void *right) {
    if (s->exact) return right;
    switch (below(s, 16)) {
    case 0: s->counted[NULL_THIS]++; return NULL;
    case 1: { void *stale = s->stale[below(s, STALE)]; if (stale) { s->counted[STALE_THIS]++; return stale; } return right; }
    case 2: s->counted[GARBAGE_THIS]++; return (void *)(uintptr_t)((next(s) & 0x00007ffffffffff8ull) | 0x1000);
    case 3: { void *other = any_held(s); s->counted[WRONG_THIS]++; return other ? other : right; }
    default: return right;
    }
}

typedef uint32_t (*Counting)(void *);
typedef int32_t (*Querying)(void *, const uint8_t *, void **);

static void release(State *s, void *object) {
    if (!object) return;
    ((Counting)(*(void ***)object)[2])(object);
    s->counted[RELEASED]++;
}

/* One reference handed out, kept as the interface it was asked as; given back when the pool is full or the
   interface is not one the caller knows. */
static void adopt(State *s, void *object, int interface) {
    if (!object) return;
    if (interface < 0 || s->count[interface] >= POOL) { release(s, object); return; }
    s->held[interface][s->count[interface]++] = object;
    s->counted[ADOPTED]++;
}

/* Gives one held reference back and keeps its address as a released one. */
static void release_one(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (!s->count[at]) continue;
        uint32_t which = (uint32_t)below(s, s->count[at]);
        void *object = s->held[at][which];
        s->held[at][which] = s->held[at][--s->count[at]];
        release(s, object);
        s->stale[s->stale_at++ % STALE] = object;
        return;
    }
}

static void query_one(State *s) {
    void *object = any_held(s);
    if (!object) return;
    int interface = -1;
    uint8_t *riid = pick_riid(s, &interface);
    void *out = (void *)0x1;
    void **into = below(s, 16) ? &out : NULL;
    int32_t status = ((Querying)(*(void ***)object)[0])(pick_this(s, object), riid, into);
    s->counted[QUERY_INTERFACES]++;
    if (into && status >= 0) adopt(s, out, interface);
    else if (into && out != NULL) s->counted[QUERY_LEFT_POINTER]++;
    free(riid);
}

static void add_ref_one(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (!s->count[at] || s->count[at] >= POOL) continue;
        void *object = s->held[at][below(s, s->count[at])];
        ((Counting)(*(void ***)object)[1])(object);
        s->held[at][s->count[at]++] = object;
        return;
    }
}
static void call_slot(State *s, uint64_t which, void *right) {
    switch (which) {
    case 0: { /* ID3DBlob::GetBufferPointer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[0]++;
        typedef uint8_t * (*F)(void *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        s->counted[REFUSED]++;
        break;
    }
    case 1: { /* ID3DBlob::GetBufferSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[1]++;
        typedef uintptr_t (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 2: { /* ID3DDestructionNotifier::RegisterDestructionCallback */
        void *this = pick_this(s, right);
        if (this == right) s->reached[2]++;
        uint8_t *w2 = out_bytes_fixed(s, 4);
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uintptr_t)pick_value(s), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < 4; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 3: { /* ID3DDestructionNotifier::UnregisterDestructionCallback */
        void *this = pick_this(s, right);
        if (this == right) s->reached[3]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 4: { /* ID3D11Asynchronous::GetDataSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[4]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 5: { /* ID3D11AuthenticatedChannel::GetCertificateSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[5]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 6: { /* ID3D11AuthenticatedChannel::GetCertificate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[6]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = out_bytes(s, n0);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 7: { /* ID3D11AuthenticatedChannel::GetChannelHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[7]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 8: { /* ID3D11BlendState::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[8]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 264);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 264);
        free((void *)a0);
        break;
    }
    case 9: { /* ID3D11BlendState1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[9]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 328);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 328);
        free((void *)a0);
        break;
    }
    case 10: { /* ID3D11Buffer::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[10]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 11: { /* ID3D11ClassInstance::GetClassLinkage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[11]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 8);
        free((void *)a0);
        break;
    }
    case 12: { /* ID3D11ClassInstance::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[12]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 32);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 32);
        free((void *)a0);
        break;
    }
    case 13: { /* ID3D11ClassInstance::GetInstanceName */
        void *this = pick_this(s, right);
        if (this == right) s->reached[13]++;
        typedef void (*F)(void *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (const uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 14: { /* ID3D11ClassInstance::GetTypeName */
        void *this = pick_this(s, right);
        if (this == right) s->reached[14]++;
        typedef void (*F)(void *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (const uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 15: { /* ID3D11ClassLinkage::GetClassInstance */
        void *this = pick_this(s, right);
        if (this == right) s->reached[15]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 7);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 16: { /* ID3D11ClassLinkage::CreateClassInstance */
        void *this = pick_this(s, right);
        if (this == right) s->reached[16]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, uint32_t, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        void **a5 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5);
        int ok = st >= 0;
        if (s->null_out == 5 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a5) adopt(s, ok ? *a5 : NULL, 7);
        free((void *)a0);
        free((void *)a5);
        break;
    }
    case 17: { /* ID3D11CommandList::GetContextFlags */
        void *this = pick_this(s, right);
        if (this == right) s->reached[17]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 18: { /* ID3D11Counter::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[18]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 19: { /* ID3D11CryptoSession::GetCryptoType */
        void *this = pick_this(s, right);
        if (this == right) s->reached[19]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 20: { /* ID3D11CryptoSession::GetDecoderProfile */
        void *this = pick_this(s, right);
        if (this == right) s->reached[20]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 21: { /* ID3D11CryptoSession::GetCertificateSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[21]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 22: { /* ID3D11CryptoSession::GetCertificate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[22]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = out_bytes(s, n0);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 23: { /* ID3D11CryptoSession::GetCryptoSessionHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[23]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 24: { /* ID3D11Debug::SetFeatureMask */
        void *this = pick_this(s, right);
        if (this == right) s->reached[24]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 25: { /* ID3D11Debug::GetFeatureMask */
        void *this = pick_this(s, right);
        if (this == right) s->reached[25]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 26: { /* ID3D11Debug::SetPresentPerRenderOpDelay */
        void *this = pick_this(s, right);
        if (this == right) s->reached[26]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 27: { /* ID3D11Debug::GetPresentPerRenderOpDelay */
        void *this = pick_this(s, right);
        if (this == right) s->reached[27]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 28: { /* ID3D11Debug::SetSwapChain */
        void *this = pick_this(s, right);
        if (this == right) s->reached[28]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 133, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 133) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 29: { /* ID3D11Debug::GetSwapChain */
        void *this = pick_this(s, right);
        if (this == right) s->reached[29]++;
        typedef int32_t (*F)(void *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a0) adopt(s, ok ? *a0 : NULL, 133);
        free((void *)a0);
        break;
    }
    case 30: { /* ID3D11Debug::ValidateContext */
        void *this = pick_this(s, right);
        if (this == right) s->reached[30]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 23, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 23) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 31: { /* ID3D11Debug::ReportLiveDeviceObjects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[31]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 32: { /* ID3D11Debug::ValidateContextForDispatch */
        void *this = pick_this(s, right);
        if (this == right) s->reached[32]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 23, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 23) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 33: { /* ID3D11DepthStencilState::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[33]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 52);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 52);
        free((void *)a0);
        break;
    }
    case 34: { /* ID3D11DepthStencilView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[34]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 35: { /* ID3D11Device::CreateBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[35]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = s->zero_checked ? zeroed(s, 24) : maybe_bytes(s, 24);
        const uint8_t *a1 = NULL;
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->zero_checked) { s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 6);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 36: { /* ID3D11Device::CreateTexture1D */
        void *this = pick_this(s, right);
        if (this == right) s->reached[36]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = s->zero_checked ? zeroed(s, 32) : maybe_bytes(s, 32);
        const uint8_t *a1 = NULL;
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->zero_checked) { s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 53);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 37: { /* ID3D11Device::CreateTexture2D */
        void *this = pick_this(s, right);
        if (this == right) s->reached[37]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = s->zero_checked ? zeroed(s, 44) : maybe_bytes(s, 44);
        const uint8_t *a1 = NULL;
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->zero_checked) { s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 54);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 38: { /* ID3D11Device::CreateTexture3D */
        void *this = pick_this(s, right);
        if (this == right) s->reached[38]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = s->zero_checked ? zeroed(s, 36) : maybe_bytes(s, 36);
        const uint8_t *a1 = NULL;
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->zero_checked) { s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 56);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 39: { /* ID3D11Device::CreateShaderResourceView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[39]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 48);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 40: { /* ID3D11Device::CreateUnorderedAccessView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[40]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 20);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 59);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 41: { /* ID3D11Device::CreateRenderTargetView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[41]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 20);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 44);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 42: { /* ID3D11Device::CreateDepthStencilView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[42]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 15);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 43: { /* ID3D11Device::CreateInputLayout */
        void *this = pick_this(s, right);
        if (this == right) s->reached[43]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *, uintptr_t, void **);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint64_t n3 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 32, MOST);
        if (a0) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) put_text(s, a0 + i * 32 + 0);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n3, 1, MOST_BYTES);
        uintptr_t a3 = (uintptr_t)n3;
        void **a4 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a4) adopt(s, ok ? *a4 : NULL, 33);
        free((void *)a0);
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 44: { /* ID3D11Device::CreateVertexShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[44]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 61);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 45: { /* ID3D11Device::CreateGeometryShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[45]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 30);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 46: { /* ID3D11Device::CreateGeometryShaderWithStreamOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[46]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, const uint8_t *, uint32_t, const uint8_t *, uint32_t, uint32_t, void *, void **);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint64_t n3 = pick_count_most(s, MOST);
        uint64_t n5 = pick_count_most(s, MOST);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        uint8_t *a2 = elements_most(s, n3, 24, MOST);
        if (a2) for (uint64_t i = 0; i < ROOM(s, n3, MOST); i++) put_text(s, a2 + i * 24 + 8);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = elements_most(s, n5, 4, MOST);
        uint32_t a5 = (uint32_t)n5;
        uint32_t a6 = (uint32_t)pick_value(s);
        void *a7 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a8 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 8) { free((void *)a8); a8 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6, a7, a8);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a8) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a8, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a8) adopt(s, ok ? *a8 : NULL, 30);
        free((void *)a0);
        free((void *)a2);
        free((void *)a4);
        free((void *)a8);
        break;
    }
    case 47: { /* ID3D11Device::CreatePixelShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[47]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 35);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 48: { /* ID3D11Device::CreateHullShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[48]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 31);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 49: { /* ID3D11Device::CreateDomainShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[49]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 28);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 50: { /* ID3D11Device::CreateComputeShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[50]++;
        typedef int32_t (*F)(void *, const uint8_t *, uintptr_t, void *, void **);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = elements_most(s, n1, 1, MOST_BYTES);
        uintptr_t a1 = (uintptr_t)n1;
        void *a2 = s->polite ? held_kind_polite(s, 8, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 8) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 10);
        free((void *)a0);
        free((void *)a3);
        break;
    }
    case 51: { /* ID3D11Device::CreateClassLinkage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[51]++;
        typedef int32_t (*F)(void *, void **);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a0) adopt(s, ok ? *a0 : NULL, 8);
        free((void *)a0);
        break;
    }
    case 52: { /* ID3D11Device::CreateBlendState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[52]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 264);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 4);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 53: { /* ID3D11Device::CreateDepthStencilState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[53]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 52);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 14);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 54: { /* ID3D11Device::CreateRasterizerState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[54]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 40);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 39);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 55: { /* ID3D11Device::CreateSamplerState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[55]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 52);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 47);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 56: { /* ID3D11Device::CreateQuery */
        void *this = pick_this(s, right);
        if (this == right) s->reached[56]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 8);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 37);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 57: { /* ID3D11Device::CreatePredicate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[57]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 8);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 36);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 58: { /* ID3D11Device::CreateCounter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[58]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 8);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 11);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 59: { /* ID3D11Device::CreateDeferredContext */
        void *this = pick_this(s, right);
        if (this == right) s->reached[59]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 23);
        free((void *)a1);
        break;
    }
    case 60: { /* ID3D11Device::OpenSharedResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[60]++;
        typedef int32_t (*F)(void *, uintptr_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 61: { /* ID3D11Device::CheckFormatSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[61]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 62: { /* ID3D11Device::CheckMultisampleQualityLevels */
        void *this = pick_this(s, right);
        if (this == right) s->reached[62]++;
        typedef int32_t (*F)(void *, int32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 63: { /* ID3D11Device::CheckCounterInfo */
        void *this = pick_this(s, right);
        if (this == right) s->reached[63]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 12);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 12);
        free((void *)a0);
        break;
    }
    case 64: { /* ID3D11Device::CheckCounter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[64]++;
        uint8_t *w1 = out_bytes_fixed(s, 4);
        uint8_t *w2 = out_bytes_fixed(s, 4);
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *, const uint8_t *, uint8_t *, const uint8_t *, uint8_t *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), w1, w2, (const uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (const uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (const uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w1) { for (uint64_t i = 0; i < 4; i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        if (w2) { for (uint64_t i = 0; i < 4; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 65: { /* ID3D11Device::CheckFeatureSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[65]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes(s, n2);
        uint32_t a2 = (uint32_t)n2;
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 66: { /* ID3D11Device::GetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[66]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 67: { /* ID3D11Device::SetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[67]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = maybe_bytes(s, 16);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 68: { /* ID3D11Device::SetPrivateDataInterface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[68]++;
        typedef int32_t (*F)(void *, const uint8_t *, void *);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        void *a1 = pick_object(s, 0);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 69: { /* ID3D11Device::GetFeatureLevel */
        void *this = pick_this(s, right);
        if (this == right) s->reached[69]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 70: { /* ID3D11Device::GetCreationFlags */
        void *this = pick_this(s, right);
        if (this == right) s->reached[70]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 71: { /* ID3D11Device::GetDeviceRemovedReason */
        void *this = pick_this(s, right);
        if (this == right) s->reached[71]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 72: { /* ID3D11Device::GetImmediateContext */
        void *this = pick_this(s, right);
        if (this == right) s->reached[72]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 23);
        free((void *)a0);
        break;
    }
    case 73: { /* ID3D11Device::SetExceptionMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[73]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[41]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 74: { /* ID3D11Device::GetExceptionMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[74]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[42]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 75: { /* ID3D11Device1::GetImmediateContext1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[75]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[43]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 24);
        free((void *)a0);
        break;
    }
    case 76: { /* ID3D11Device1::CreateDeferredContext1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[76]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[44]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 24);
        free((void *)a1);
        break;
    }
    case 77: { /* ID3D11Device1::CreateBlendState1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[77]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[45]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 328);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 5);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 78: { /* ID3D11Device1::CreateRasterizerState1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[78]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[46]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 44);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 40);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 79: { /* ID3D11Device1::CreateDeviceContextState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[79]++;
        typedef int32_t (*F)(void *, uint32_t, const uint8_t *, uint32_t, uint32_t, const uint8_t *, uint8_t *, void **);
        F f = (F)((*(void ***)right)[47]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = elements_most(s, n2, 4, MOST);
        uint32_t a2 = (uint32_t)n2;
        uint32_t a3 = (uint32_t)pick_value(s);
        uint8_t *a4 = maybe_bytes(s, 16);
        uint8_t *a5 = out_bytes_fixed(s, 4);
        void **a6 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a6) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a6, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 5, a5, 4);
        if (a6) adopt(s, ok ? *a6 : NULL, 77);
        free((void *)a1);
        free((void *)a4);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 80: { /* ID3D11Device1::OpenSharedResource1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[80]++;
        typedef int32_t (*F)(void *, uintptr_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[48]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 81: { /* ID3D11Device1::OpenSharedResourceByName */
        void *this = pick_this(s, right);
        if (this == right) s->reached[81]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[49]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 2);
        uint32_t a1 = (uint32_t)pick_value(s);
        int a2_interface = -1;
        uint8_t *a2 = pick_riid(s, &a2_interface);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, a2_interface);
        free((void *)a0);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 82: { /* ID3D11Device2::GetImmediateContext2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[82]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[50]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 25);
        free((void *)a0);
        break;
    }
    case 83: { /* ID3D11Device2::CreateDeferredContext2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[83]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[51]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 25);
        free((void *)a1);
        break;
    }
    case 84: { /* ID3D11Device2::GetResourceTiling */
        void *this = pick_this(s, right);
        if (this == right) s->reached[84]++;
        uint8_t *w1 = out_bytes_fixed(s, 4);
        uint8_t *w2 = out_bytes_fixed(s, 12);
        uint8_t *w3 = out_bytes_fixed(s, 12);
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *, uint8_t *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[52]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), w1, w2, w3, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        if (w1) { for (uint64_t i = 0; i < 4; i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        if (w2) { for (uint64_t i = 0; i < 12; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        if (w3) { for (uint64_t i = 0; i < 12; i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 85: { /* ID3D11Device2::CheckMultisampleQualityLevels1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[85]++;
        typedef int32_t (*F)(void *, int32_t, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[53]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        free((void *)a3);
        break;
    }
    case 86: { /* ID3D11Device3::CreateTexture2D1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[86]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[54]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 87: { /* ID3D11Device3::CreateTexture3D1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[87]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[55]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 88: { /* ID3D11Device3::CreateRasterizerState2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[88]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[56]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 48);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 41);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 89: { /* ID3D11Device3::CreateShaderResourceView1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[89]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[57]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 28);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 49);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 90: { /* ID3D11Device3::CreateUnorderedAccessView1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[90]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[58]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 60);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 91: { /* ID3D11Device3::CreateRenderTargetView1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[91]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[59]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 45);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 92: { /* ID3D11Device3::CreateQuery1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[92]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[60]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 12);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 38);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 93: { /* ID3D11Device3::GetImmediateContext3 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[93]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[61]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 26);
        free((void *)a0);
        break;
    }
    case 94: { /* ID3D11Device3::CreateDeferredContext3 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[94]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[62]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 26);
        free((void *)a1);
        break;
    }
    case 95: { /* ID3D11Device3::WriteToSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[95]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[63]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 96: { /* ID3D11Device3::ReadFromSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[96]++;
        typedef void (*F)(void *, uint8_t *, uint32_t, uint32_t, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[64]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint32_t)pick_value(s), (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 97: { /* ID3D11Device4::RegisterDeviceRemovedEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[97]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[65]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 98: { /* ID3D11Device4::UnregisterDeviceRemoved */
        void *this = pick_this(s, right);
        if (this == right) s->reached[98]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[66]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 99: { /* ID3D11Device5::OpenSharedFence */
        void *this = pick_this(s, right);
        if (this == right) s->reached[99]++;
        typedef int32_t (*F)(void *, uintptr_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[67]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 100: { /* ID3D11Device5::CreateFence */
        void *this = pick_this(s, right);
        if (this == right) s->reached[100]++;
        typedef int32_t (*F)(void *, uint64_t, int32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[68]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int a2_interface = -1;
        uint8_t *a2 = pick_riid(s, &a2_interface);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, a2_interface);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 101: { /* ID3D11DeviceChild::GetDevice */
        void *this = pick_this(s, right);
        if (this == right) s->reached[101]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 16);
        free((void *)a0);
        break;
    }
    case 102: { /* ID3D11DeviceChild::GetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[102]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 103: { /* ID3D11DeviceChild::SetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[103]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = maybe_bytes(s, 16);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 104: { /* ID3D11DeviceChild::SetPrivateDataInterface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[104]++;
        typedef int32_t (*F)(void *, const uint8_t *, void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        void *a1 = pick_object(s, 0);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 105: { /* ID3D11DeviceContext::VSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[105]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 106: { /* ID3D11DeviceContext::PSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[106]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 107: { /* ID3D11DeviceContext::PSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[107]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 35, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 35) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 108: { /* ID3D11DeviceContext::PSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[108]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 109: { /* ID3D11DeviceContext::VSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[109]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 61, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 61) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 110: { /* ID3D11DeviceContext::DrawIndexed */
        void *this = pick_this(s, right);
        if (this == right) s->reached[110]++;
        typedef void (*F)(void *, uint32_t, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 111: { /* ID3D11DeviceContext::Draw */
        void *this = pick_this(s, right);
        if (this == right) s->reached[111]++;
        typedef void (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 112: { /* ID3D11DeviceContext::Map */
        void *this = pick_this(s, right);
        if (this == right) s->reached[112]++;
        typedef int32_t (*F)(void *, void *, uint32_t, int32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint8_t *a4 = out_bytes_fixed(s, 16);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, 16)) s->counted[FAILED_OUT_WRONG]++; }
        free((void *)a4);
        break;
    }
    case 113: { /* ID3D11DeviceContext::Unmap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[113]++;
        typedef void (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 114: { /* ID3D11DeviceContext::PSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[114]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 115: { /* ID3D11DeviceContext::IASetInputLayout */
        void *this = pick_this(s, right);
        if (this == right) s->reached[115]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 33, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 33) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 116: { /* ID3D11DeviceContext::IASetVertexBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[116]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 117: { /* ID3D11DeviceContext::IASetIndexBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[117]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 118: { /* ID3D11DeviceContext::DrawIndexedInstanced */
        void *this = pick_this(s, right);
        if (this == right) s->reached[118]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 119: { /* ID3D11DeviceContext::DrawInstanced */
        void *this = pick_this(s, right);
        if (this == right) s->reached[119]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 120: { /* ID3D11DeviceContext::GSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[120]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 121: { /* ID3D11DeviceContext::GSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[121]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 30, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 30) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 122: { /* ID3D11DeviceContext::IASetPrimitiveTopology */
        void *this = pick_this(s, right);
        if (this == right) s->reached[122]++;
        typedef void (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 123: { /* ID3D11DeviceContext::VSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[123]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 124: { /* ID3D11DeviceContext::VSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[124]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 125: { /* ID3D11DeviceContext::Begin */
        void *this = pick_this(s, right);
        if (this == right) s->reached[125]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 2, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 2) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 126: { /* ID3D11DeviceContext::End */
        void *this = pick_this(s, right);
        if (this == right) s->reached[126]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 2, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 2) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 127: { /* ID3D11DeviceContext::GetData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[127]++;
        typedef int32_t (*F)(void *, void *, uint8_t *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 2, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 2) : pick_object(s, 1);
        uint8_t *a1 = out_bytes(s, n2);
        uint32_t a2 = (uint32_t)n2;
        uint32_t a3 = (uint32_t)pick_value(s);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 128: { /* ID3D11DeviceContext::SetPredication */
        void *this = pick_this(s, right);
        if (this == right) s->reached[128]++;
        typedef void (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 36, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 36) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 129: { /* ID3D11DeviceContext::GSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[129]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 130: { /* ID3D11DeviceContext::GSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[130]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 131: { /* ID3D11DeviceContext::OMSetRenderTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[131]++;
        typedef void (*F)(void *, uint32_t, void *const *, void *);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 44, 1) : pick_object(s, 1);
        void *a2 = s->polite ? held_kind_polite(s, 15, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 15) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 132: { /* ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews */
        void *this = pick_this(s, right);
        if (this == right) s->reached[132]++;
        typedef void (*F)(void *, uint32_t, void *const *, void *, uint32_t, uint32_t, void *const *, const uint8_t *);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint64_t n4 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 44, 1) : pick_object(s, 1);
        void *a2 = s->polite ? held_kind_polite(s, 15, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 15) : pick_object(s, 1);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint32_t a4 = (uint32_t)n4;
        void **a5 = (void **)elements(s, n4, sizeof(void *));
        if (a5) for (uint64_t i = 0; i < ROOM(s, n4, MOST); i++) a5[i] = s->limit_on ? held_kind_polite(s, 59, 1) : pick_object(s, 1);
        uint8_t *a6 = elements_most(s, n4, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 133: { /* ID3D11DeviceContext::OMSetBlendState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[133]++;
        typedef void (*F)(void *, void *, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 4, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 4) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 134: { /* ID3D11DeviceContext::OMSetDepthStencilState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[134]++;
        typedef void (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 14, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 14) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 135: { /* ID3D11DeviceContext::SOSetTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[135]++;
        typedef void (*F)(void *, uint32_t, void *const *, const uint8_t *);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a2 = elements_most(s, n0, 4, MOST);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 136: { /* ID3D11DeviceContext::DrawAuto */
        void *this = pick_this(s, right);
        if (this == right) s->reached[136]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 137: { /* ID3D11DeviceContext::DrawIndexedInstancedIndirect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[137]++;
        typedef void (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 138: { /* ID3D11DeviceContext::DrawInstancedIndirect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[138]++;
        typedef void (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 139: { /* ID3D11DeviceContext::Dispatch */
        void *this = pick_this(s, right);
        if (this == right) s->reached[139]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[41]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 140: { /* ID3D11DeviceContext::DispatchIndirect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[140]++;
        typedef void (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[42]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 141: { /* ID3D11DeviceContext::RSSetState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[141]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[43]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 39, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 39) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 142: { /* ID3D11DeviceContext::RSSetViewports */
        void *this = pick_this(s, right);
        if (this == right) s->reached[142]++;
        typedef void (*F)(void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[44]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = elements_most(s, n0, 24, MOST);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 143: { /* ID3D11DeviceContext::RSSetScissorRects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[143]++;
        typedef void (*F)(void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[45]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = elements_most(s, n0, 16, MOST);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 144: { /* ID3D11DeviceContext::CopySubresourceRegion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[144]++;
        typedef void (*F)(void *, void *, uint32_t, uint32_t, uint32_t, uint32_t, void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[46]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        void *a5 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a6 = (uint32_t)pick_value(s);
        uint8_t *a7 = maybe_bytes(s, 24);
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a7);
        break;
    }
    case 145: { /* ID3D11DeviceContext::CopyResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[145]++;
        typedef void (*F)(void *, void *, void *);
        F f = (F)((*(void ***)right)[47]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 146: { /* ID3D11DeviceContext::UpdateSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[146]++;
        typedef void (*F)(void *, void *, uint32_t, const uint8_t *, const uint8_t *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[48]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 24);
        const uint8_t *a3 = NULL;
        uint32_t a4 = (uint32_t)pick_value(s);
        uint32_t a5 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 147: { /* ID3D11DeviceContext::CopyStructureCount */
        void *this = pick_this(s, right);
        if (this == right) s->reached[147]++;
        typedef void (*F)(void *, void *, uint32_t, void *);
        F f = (F)((*(void ***)right)[49]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        void *a2 = s->polite ? held_kind_polite(s, 59, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 59) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 148: { /* ID3D11DeviceContext::ClearRenderTargetView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[148]++;
        typedef void (*F)(void *, void *, const uint8_t *);
        F f = (F)((*(void ***)right)[50]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 44, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 44) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 149: { /* ID3D11DeviceContext::ClearUnorderedAccessViewUint */
        void *this = pick_this(s, right);
        if (this == right) s->reached[149]++;
        typedef void (*F)(void *, void *, const uint8_t *);
        F f = (F)((*(void ***)right)[51]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 59, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 59) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 150: { /* ID3D11DeviceContext::ClearUnorderedAccessViewFloat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[150]++;
        typedef void (*F)(void *, void *, const uint8_t *);
        F f = (F)((*(void ***)right)[52]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 59, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 59) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 151: { /* ID3D11DeviceContext::ClearDepthStencilView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[151]++;
        typedef void (*F)(void *, void *, uint32_t, float, uint8_t);
        F f = (F)((*(void ***)right)[53]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 15, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 15) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        float a2 = (float)pick_float(s);
        uint8_t a3 = (uint8_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 152: { /* ID3D11DeviceContext::GenerateMips */
        void *this = pick_this(s, right);
        if (this == right) s->reached[152]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[54]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 48, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 48) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 153: { /* ID3D11DeviceContext::SetResourceMinLOD */
        void *this = pick_this(s, right);
        if (this == right) s->reached[153]++;
        typedef void (*F)(void *, void *, float);
        F f = (F)((*(void ***)right)[55]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        float a1 = (float)pick_float(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 154: { /* ID3D11DeviceContext::GetResourceMinLOD */
        void *this = pick_this(s, right);
        if (this == right) s->reached[154]++;
        typedef float (*F)(void *, void *);
        F f = (F)((*(void ***)right)[56]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 155: { /* ID3D11DeviceContext::ResolveSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[155]++;
        typedef void (*F)(void *, void *, uint32_t, void *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[57]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        void *a2 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a3 = (uint32_t)pick_value(s);
        int32_t a4 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 156: { /* ID3D11DeviceContext::ExecuteCommandList */
        void *this = pick_this(s, right);
        if (this == right) s->reached[156]++;
        typedef void (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[58]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 9, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 9) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 157: { /* ID3D11DeviceContext::HSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[157]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[59]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 158: { /* ID3D11DeviceContext::HSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[158]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[60]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 31, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 31) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 159: { /* ID3D11DeviceContext::HSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[159]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[61]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 160: { /* ID3D11DeviceContext::HSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[160]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[62]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 161: { /* ID3D11DeviceContext::DSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[161]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[63]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 162: { /* ID3D11DeviceContext::DSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[162]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[64]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 28, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 28) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 163: { /* ID3D11DeviceContext::DSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[163]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[65]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 164: { /* ID3D11DeviceContext::DSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[164]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[66]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 165: { /* ID3D11DeviceContext::CSSetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[165]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[67]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 48, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 166: { /* ID3D11DeviceContext::CSSetUnorderedAccessViews */
        void *this = pick_this(s, right);
        if (this == right) s->reached[166]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *);
        F f = (F)((*(void ***)right)[68]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 59, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 167: { /* ID3D11DeviceContext::CSSetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[167]++;
        typedef void (*F)(void *, void *, void *const *, uint32_t);
        F f = (F)((*(void ***)right)[69]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 10, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 10) : pick_object(s, 1);
        void **a1 = (void **)elements(s, n2, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n2, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 7, 1) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 168: { /* ID3D11DeviceContext::CSSetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[168]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[70]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 47, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 169: { /* ID3D11DeviceContext::CSSetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[169]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[71]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 170: { /* ID3D11DeviceContext::VSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[170]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[72]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 171: { /* ID3D11DeviceContext::PSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[171]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[73]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 172: { /* ID3D11DeviceContext::PSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[172]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[74]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 173: { /* ID3D11DeviceContext::PSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[173]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[75]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 174: { /* ID3D11DeviceContext::VSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[174]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[76]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 175: { /* ID3D11DeviceContext::PSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[175]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[77]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 176: { /* ID3D11DeviceContext::IAGetInputLayout */
        void *this = pick_this(s, right);
        if (this == right) s->reached[176]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[78]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 33);
        free((void *)a0);
        break;
    }
    case 177: { /* ID3D11DeviceContext::IAGetVertexBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[177]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[79]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 178: { /* ID3D11DeviceContext::IAGetIndexBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[178]++;
        typedef void (*F)(void *, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[80]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (a0) adopt(s, ok ? *a0 : NULL, 6);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 179: { /* ID3D11DeviceContext::GSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[179]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[81]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 180: { /* ID3D11DeviceContext::GSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[180]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[82]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 181: { /* ID3D11DeviceContext::IAGetPrimitiveTopology */
        void *this = pick_this(s, right);
        if (this == right) s->reached[181]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[83]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 182: { /* ID3D11DeviceContext::VSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[182]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[84]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 183: { /* ID3D11DeviceContext::VSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[183]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[85]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 184: { /* ID3D11DeviceContext::GetPredication */
        void *this = pick_this(s, right);
        if (this == right) s->reached[184]++;
        typedef void (*F)(void *, void **, uint8_t *);
        F f = (F)((*(void ***)right)[86]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (a0) adopt(s, ok ? *a0 : NULL, 36);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 185: { /* ID3D11DeviceContext::GSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[185]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[87]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 186: { /* ID3D11DeviceContext::GSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[186]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[88]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 187: { /* ID3D11DeviceContext::OMGetRenderTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[187]++;
        typedef void (*F)(void *, uint32_t, void **, void **);
        F f = (F)((*(void ***)right)[89]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)out_elements(s, n0, sizeof(void *));
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a1 && n0 <= MOST) for (uint64_t i = 0; i < n0; i++) adopt(s, ok ? a1[i] : NULL, 44);
        if (a2) adopt(s, ok ? *a2 : NULL, 15);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 188: { /* ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews */
        void *this = pick_this(s, right);
        if (this == right) s->reached[188]++;
        typedef void (*F)(void *, uint32_t, void **, void **, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[90]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint64_t n4 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)out_elements(s, n0, sizeof(void *));
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint32_t a3 = (uint32_t)pick_value(s);
        uint32_t a4 = (uint32_t)n4;
        void **a5 = (void **)out_elements(s, n4, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4, a5);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a1 && n0 <= MOST) for (uint64_t i = 0; i < n0; i++) adopt(s, ok ? a1[i] : NULL, 44);
        if (a2) adopt(s, ok ? *a2 : NULL, 15);
        if (a5 && n4 <= MOST) for (uint64_t i = 0; i < n4; i++) adopt(s, ok ? a5[i] : NULL, 59);
        free((void *)a1);
        free((void *)a2);
        free((void *)a5);
        break;
    }
    case 189: { /* ID3D11DeviceContext::OMGetBlendState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[189]++;
        typedef void (*F)(void *, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[91]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a1 = out_bytes_fixed(s, 16);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 16);
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (a0) adopt(s, ok ? *a0 : NULL, 4);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 190: { /* ID3D11DeviceContext::OMGetDepthStencilState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[190]++;
        typedef void (*F)(void *, void **, uint8_t *);
        F f = (F)((*(void ***)right)[92]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (a0) adopt(s, ok ? *a0 : NULL, 14);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 191: { /* ID3D11DeviceContext::SOGetTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[191]++;
        typedef void (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[93]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)out_elements(s, n0, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a1 && n0 <= MOST) for (uint64_t i = 0; i < n0; i++) adopt(s, ok ? a1[i] : NULL, 6);
        free((void *)a1);
        break;
    }
    case 192: { /* ID3D11DeviceContext::RSGetState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[192]++;
        typedef void (*F)(void *, void **);
        F f = (F)((*(void ***)right)[94]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a0) adopt(s, ok ? *a0 : NULL, 39);
        free((void *)a0);
        break;
    }
    case 193: { /* ID3D11DeviceContext::RSGetViewports */
        void *this = pick_this(s, right);
        if (this == right) s->reached[193]++;
        typedef void (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[95]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint8_t *a0 = (uint8_t *)count_cell(s, n0);
        uint8_t *a1 = out_elements(s, n0, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 194: { /* ID3D11DeviceContext::RSGetScissorRects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[194]++;
        typedef void (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[96]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint8_t *a0 = (uint8_t *)count_cell(s, n0);
        uint8_t *a1 = out_elements(s, n0, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 195: { /* ID3D11DeviceContext::HSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[195]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[97]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 196: { /* ID3D11DeviceContext::HSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[196]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[98]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 197: { /* ID3D11DeviceContext::HSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[197]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[99]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 198: { /* ID3D11DeviceContext::HSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[198]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[100]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 199: { /* ID3D11DeviceContext::DSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[199]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[101]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 200: { /* ID3D11DeviceContext::DSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[200]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[102]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 201: { /* ID3D11DeviceContext::DSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[201]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[103]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 202: { /* ID3D11DeviceContext::DSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[202]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[104]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 203: { /* ID3D11DeviceContext::CSGetShaderResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[203]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[105]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 48);
        free((void *)a2);
        break;
    }
    case 204: { /* ID3D11DeviceContext::CSGetUnorderedAccessViews */
        void *this = pick_this(s, right);
        if (this == right) s->reached[204]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[106]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 59);
        free((void *)a2);
        break;
    }
    case 205: { /* ID3D11DeviceContext::CSGetShader */
        void *this = pick_this(s, right);
        if (this == right) s->reached[205]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[107]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 206: { /* ID3D11DeviceContext::CSGetSamplers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[206]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[108]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 47);
        free((void *)a2);
        break;
    }
    case 207: { /* ID3D11DeviceContext::CSGetConstantBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[207]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **);
        F f = (F)((*(void ***)right)[109]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        break;
    }
    case 208: { /* ID3D11DeviceContext::ClearState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[208]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[110]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 209: { /* ID3D11DeviceContext::Flush */
        void *this = pick_this(s, right);
        if (this == right) s->reached[209]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[111]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 210: { /* ID3D11DeviceContext::GetType */
        void *this = pick_this(s, right);
        if (this == right) s->reached[210]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[112]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 211: { /* ID3D11DeviceContext::GetContextFlags */
        void *this = pick_this(s, right);
        if (this == right) s->reached[211]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[113]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 212: { /* ID3D11DeviceContext::FinishCommandList */
        void *this = pick_this(s, right);
        if (this == right) s->reached[212]++;
        typedef int32_t (*F)(void *, int32_t, void **);
        F f = (F)((*(void ***)right)[114]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 9);
        free((void *)a1);
        break;
    }
    case 213: { /* ID3D11DeviceContext1::CopySubresourceRegion1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[213]++;
        typedef void (*F)(void *, void *, uint32_t, uint32_t, uint32_t, uint32_t, void *, uint32_t, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[115]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        void *a5 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a6 = (uint32_t)pick_value(s);
        uint8_t *a7 = maybe_bytes(s, 24);
        uint32_t a8 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7, a8);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a7);
        break;
    }
    case 214: { /* ID3D11DeviceContext1::UpdateSubresource1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[214]++;
        typedef void (*F)(void *, void *, uint32_t, const uint8_t *, const uint8_t *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[116]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 24);
        const uint8_t *a3 = NULL;
        uint32_t a4 = (uint32_t)pick_value(s);
        uint32_t a5 = (uint32_t)pick_value(s);
        uint32_t a6 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 215: { /* ID3D11DeviceContext1::DiscardResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[215]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[117]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 216: { /* ID3D11DeviceContext1::DiscardView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[216]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[118]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 76, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 76) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 217: { /* ID3D11DeviceContext1::VSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[217]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[119]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 218: { /* ID3D11DeviceContext1::HSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[218]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[120]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 219: { /* ID3D11DeviceContext1::DSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[219]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[121]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 220: { /* ID3D11DeviceContext1::GSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[220]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[122]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 221: { /* ID3D11DeviceContext1::PSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[221]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[123]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 222: { /* ID3D11DeviceContext1::CSSetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[222]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void *const *, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[124]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)elements(s, n1, sizeof(void *));
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) a2[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        uint8_t *a3 = elements_most(s, n1, 4, MOST);
        uint8_t *a4 = elements_most(s, n1, 4, MOST);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 223: { /* ID3D11DeviceContext1::VSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[223]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[125]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 224: { /* ID3D11DeviceContext1::HSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[224]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[126]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 225: { /* ID3D11DeviceContext1::DSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[225]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[127]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 226: { /* ID3D11DeviceContext1::GSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[226]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[128]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 227: { /* ID3D11DeviceContext1::PSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[227]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[129]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 228: { /* ID3D11DeviceContext1::CSGetConstantBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[228]++;
        typedef void (*F)(void *, uint32_t, uint32_t, void **, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[130]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        void **a2 = (void **)out_elements(s, n1, sizeof(void *));
        uint8_t *a3 = out_elements(s, n1, 4);
        uint8_t *a4 = out_elements(s, n1, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a2 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a2[i] : NULL, 6);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 229: { /* ID3D11DeviceContext1::SwapDeviceContextState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[229]++;
        typedef void (*F)(void *, void *, void **);
        F f = (F)((*(void ***)right)[131]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 77, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 77) : pick_object(s, 1);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a1) adopt(s, ok ? *a1 : NULL, 77);
        free((void *)a1);
        break;
    }
    case 230: { /* ID3D11DeviceContext1::ClearView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[230]++;
        typedef void (*F)(void *, void *, const uint8_t *, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[132]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n3 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 76, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 76) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint8_t *a2 = elements_most(s, n3, 16, MOST);
        uint32_t a3 = (uint32_t)n3;
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 231: { /* ID3D11DeviceContext1::DiscardView1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[231]++;
        typedef void (*F)(void *, void *, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[133]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 76, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 76) : pick_object(s, 1);
        uint8_t *a1 = elements_most(s, n2, 16, MOST);
        uint32_t a2 = (uint32_t)n2;
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 232: { /* ID3D11DeviceContext2::UpdateTileMappings */
        void *this = pick_this(s, right);
        if (this == right) s->reached[232]++;
        typedef int32_t (*F)(void *, void *, uint32_t, const uint8_t *, const uint8_t *, void *, uint32_t, const uint8_t *, const uint8_t *, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[134]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint64_t n5 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 16, MOST);
        uint8_t *a3 = elements_most(s, n1, 16, MOST);
        void *a4 = s->polite ? held_kind_polite(s, 6, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint32_t a5 = (uint32_t)n5;
        uint8_t *a6 = elements_most(s, n5, 4, MOST);
        uint8_t *a7 = elements_most(s, n5, 4, MOST);
        uint8_t *a8 = elements_most(s, n5, 4, MOST);
        uint32_t a9 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a3);
        free((void *)a6);
        free((void *)a7);
        free((void *)a8);
        break;
    }
    case 233: { /* ID3D11DeviceContext2::CopyTileMappings */
        void *this = pick_this(s, right);
        if (this == right) s->reached[233]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void *, const uint8_t *, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[135]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        void *a2 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a3 = maybe_bytes(s, 16);
        uint8_t *a4 = maybe_bytes(s, 16);
        uint32_t a5 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2, a3, a4, a5);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 234: { /* ID3D11DeviceContext2::CopyTiles */
        void *this = pick_this(s, right);
        if (this == right) s->reached[234]++;
        typedef void (*F)(void *, void *, const uint8_t *, const uint8_t *, void *, uint64_t, uint32_t);
        F f = (F)((*(void ***)right)[136]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint8_t *a2 = maybe_bytes(s, 16);
        void *a3 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint64_t a4 = (uint64_t)pick_value(s);
        uint32_t a5 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 235: { /* ID3D11DeviceContext2::UpdateTiles */
        void *this = pick_this(s, right);
        if (this == right) s->reached[235]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[137]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 236: { /* ID3D11DeviceContext2::ResizeTilePool */
        void *this = pick_this(s, right);
        if (this == right) s->reached[236]++;
        typedef int32_t (*F)(void *, void *, uint64_t);
        F f = (F)((*(void ***)right)[138]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 6, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 6) : pick_object(s, 1);
        uint64_t a1 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 237: { /* ID3D11DeviceContext2::TiledResourceBarrier */
        void *this = pick_this(s, right);
        if (this == right) s->reached[237]++;
        typedef void (*F)(void *, void *, void *);
        F f = (F)((*(void ***)right)[139]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 22, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 22) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 22, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 22) : pick_object(s, 1);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 238: { /* ID3D11DeviceContext2::IsAnnotationEnabled */
        void *this = pick_this(s, right);
        if (this == right) s->reached[238]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[140]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 239: { /* ID3D11DeviceContext2::SetMarkerInt */
        void *this = pick_this(s, right);
        if (this == right) s->reached[239]++;
        typedef void (*F)(void *, const uint8_t *, int32_t);
        F f = (F)((*(void ***)right)[141]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 2);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 240: { /* ID3D11DeviceContext2::BeginEventInt */
        void *this = pick_this(s, right);
        if (this == right) s->reached[240]++;
        typedef void (*F)(void *, const uint8_t *, int32_t);
        F f = (F)((*(void ***)right)[142]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 2);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 241: { /* ID3D11DeviceContext2::EndEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[241]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[143]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 242: { /* ID3D11DeviceContext3::Flush1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[242]++;
        typedef void (*F)(void *, int32_t, uintptr_t);
        F f = (F)((*(void ***)right)[144]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 243: { /* ID3D11DeviceContext3::SetHardwareProtectionState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[243]++;
        typedef void (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[145]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 244: { /* ID3D11DeviceContext3::GetHardwareProtectionState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[244]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[146]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 245: { /* ID3D11DeviceContext4::Signal */
        void *this = pick_this(s, right);
        if (this == right) s->reached[245]++;
        typedef int32_t (*F)(void *, void *, uint64_t);
        F f = (F)((*(void ***)right)[147]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 29, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 29) : pick_object(s, 1);
        uint64_t a1 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 246: { /* ID3D11DeviceContext4::Wait */
        void *this = pick_this(s, right);
        if (this == right) s->reached[246]++;
        typedef int32_t (*F)(void *, void *, uint64_t);
        F f = (F)((*(void ***)right)[148]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 29, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 29) : pick_object(s, 1);
        uint64_t a1 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 247: { /* ID3D11Fence::CreateSharedHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[247]++;
        uint8_t *w3 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, uint8_t *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (const uint8_t *)pick_object(s, 1), w3) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w3) { for (uint64_t i = 0; i < 8; i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 248: { /* ID3D11Fence::GetCompletedValue */
        void *this = pick_this(s, right);
        if (this == right) s->reached[248]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 249: { /* ID3D11Fence::SetEventOnCompletion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[249]++;
        typedef int32_t (*F)(void *, uint64_t, uintptr_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 250: { /* ID3D11InfoQueue::SetMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[250]++;
        typedef int32_t (*F)(void *, uint64_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 251: { /* ID3D11InfoQueue::ClearStoredMessages */
        void *this = pick_this(s, right);
        if (this == right) s->reached[251]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 252: { /* ID3D11InfoQueue::GetMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[252]++;
        typedef int32_t (*F)(void *, uint64_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint64_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 253: { /* ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[253]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 254: { /* ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[254]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 255: { /* ID3D11InfoQueue::GetNumStoredMessages */
        void *this = pick_this(s, right);
        if (this == right) s->reached[255]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 256: { /* ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[256]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 257: { /* ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[257]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 258: { /* ID3D11InfoQueue::GetMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[258]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 259: { /* ID3D11InfoQueue::AddStorageFilterEntries */
        void *this = pick_this(s, right);
        if (this == right) s->reached[259]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 260: { /* ID3D11InfoQueue::GetStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[260]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 261: { /* ID3D11InfoQueue::ClearStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[261]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 262: { /* ID3D11InfoQueue::PushEmptyStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[262]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 263: { /* ID3D11InfoQueue::PushCopyOfStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[263]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 264: { /* ID3D11InfoQueue::PushStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[264]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 265: { /* ID3D11InfoQueue::PopStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[265]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 266: { /* ID3D11InfoQueue::GetStorageFilterStackSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[266]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 267: { /* ID3D11InfoQueue::AddRetrievalFilterEntries */
        void *this = pick_this(s, right);
        if (this == right) s->reached[267]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 268: { /* ID3D11InfoQueue::GetRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[268]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 269: { /* ID3D11InfoQueue::ClearRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[269]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 270: { /* ID3D11InfoQueue::PushEmptyRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[270]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 271: { /* ID3D11InfoQueue::PushCopyOfRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[271]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 272: { /* ID3D11InfoQueue::PushRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[272]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 273: { /* ID3D11InfoQueue::PopRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[273]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 274: { /* ID3D11InfoQueue::GetRetrievalFilterStackSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[274]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 275: { /* ID3D11InfoQueue::AddMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[275]++;
        typedef int32_t (*F)(void *, int32_t, int32_t, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint8_t *a3 = pick_text(s, 1);
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 276: { /* ID3D11InfoQueue::AddApplicationMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[276]++;
        typedef int32_t (*F)(void *, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = pick_text(s, 1);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 277: { /* ID3D11InfoQueue::SetBreakOnCategory */
        void *this = pick_this(s, right);
        if (this == right) s->reached[277]++;
        typedef int32_t (*F)(void *, int32_t, int32_t);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 278: { /* ID3D11InfoQueue::SetBreakOnSeverity */
        void *this = pick_this(s, right);
        if (this == right) s->reached[278]++;
        typedef int32_t (*F)(void *, int32_t, int32_t);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 279: { /* ID3D11InfoQueue::SetBreakOnID */
        void *this = pick_this(s, right);
        if (this == right) s->reached[279]++;
        typedef int32_t (*F)(void *, int32_t, int32_t);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 280: { /* ID3D11InfoQueue::GetBreakOnCategory */
        void *this = pick_this(s, right);
        if (this == right) s->reached[280]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 281: { /* ID3D11InfoQueue::GetBreakOnSeverity */
        void *this = pick_this(s, right);
        if (this == right) s->reached[281]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 282: { /* ID3D11InfoQueue::GetBreakOnID */
        void *this = pick_this(s, right);
        if (this == right) s->reached[282]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 283: { /* ID3D11InfoQueue::SetMuteDebugOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[283]++;
        typedef void (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 284: { /* ID3D11InfoQueue::GetMuteDebugOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[284]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 285: { /* ID3D11Multithread::Enter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[285]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 286: { /* ID3D11Multithread::Leave */
        void *this = pick_this(s, right);
        if (this == right) s->reached[286]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 287: { /* ID3D11Multithread::SetMultithreadProtected */
        void *this = pick_this(s, right);
        if (this == right) s->reached[287]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 288: { /* ID3D11Multithread::GetMultithreadProtected */
        void *this = pick_this(s, right);
        if (this == right) s->reached[288]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 289: { /* ID3D11Query::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[289]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 290: { /* ID3D11Query1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[290]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 12);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 12);
        free((void *)a0);
        break;
    }
    case 291: { /* ID3D11RasterizerState::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[291]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 40);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 40);
        free((void *)a0);
        break;
    }
    case 292: { /* ID3D11RasterizerState1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[292]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 44);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 44);
        free((void *)a0);
        break;
    }
    case 293: { /* ID3D11RasterizerState2::GetDesc2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[293]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 48);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 48);
        free((void *)a0);
        break;
    }
    case 294: { /* ID3D11RefDefaultTrackingOptions::SetTrackingOptions */
        void *this = pick_this(s, right);
        if (this == right) s->reached[294]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 295: { /* ID3D11RefTrackingOptions::SetTrackingOptions */
        void *this = pick_this(s, right);
        if (this == right) s->reached[295]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 296: { /* ID3D11RenderTargetView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[296]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 20);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 20);
        free((void *)a0);
        break;
    }
    case 297: { /* ID3D11RenderTargetView1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[297]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 298: { /* ID3D11Resource::GetType */
        void *this = pick_this(s, right);
        if (this == right) s->reached[298]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 299: { /* ID3D11Resource::SetEvictionPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[299]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 300: { /* ID3D11Resource::GetEvictionPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[300]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 301: { /* ID3D11SamplerState::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[301]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 52);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 52);
        free((void *)a0);
        break;
    }
    case 302: { /* ID3D11ShaderResourceView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[302]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 303: { /* ID3D11ShaderResourceView1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[303]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 28);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 28);
        free((void *)a0);
        break;
    }
    case 304: { /* ID3D11ShaderTrace::TraceReady */
        void *this = pick_this(s, right);
        if (this == right) s->reached[304]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 305: { /* ID3D11ShaderTrace::ResetTrace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[305]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 306: { /* ID3D11ShaderTrace::GetTraceStats */
        void *this = pick_this(s, right);
        if (this == right) s->reached[306]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8616);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8616)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8616);
        free((void *)a0);
        break;
    }
    case 307: { /* ID3D11ShaderTrace::PSSelectStamp */
        void *this = pick_this(s, right);
        if (this == right) s->reached[307]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 308: { /* ID3D11ShaderTrace::GetInitialRegisterContents */
        void *this = pick_this(s, right);
        if (this == right) s->reached[308]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 12);
        uint8_t *a1 = out_bytes_fixed(s, 20);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 20);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 309: { /* ID3D11ShaderTrace::GetStep */
        void *this = pick_this(s, right);
        if (this == right) s->reached[309]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 24);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 24)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 24);
        free((void *)a1);
        break;
    }
    case 310: { /* ID3D11ShaderTrace::GetWrittenRegister */
        void *this = pick_this(s, right);
        if (this == right) s->reached[310]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 12);
        uint8_t *a3 = out_bytes_fixed(s, 20);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 12)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 12);
        if (ok && s->keep_mode) note_out(s, 3, a3, 20);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 311: { /* ID3D11ShaderTrace::GetReadRegister */
        void *this = pick_this(s, right);
        if (this == right) s->reached[311]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 12);
        uint8_t *a3 = out_bytes_fixed(s, 20);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 12)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 12);
        if (ok && s->keep_mode) note_out(s, 3, a3, 20);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 312: { /* ID3D11ShaderTraceFactory::CreateShaderTrace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[312]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uint8_t *a1 = maybe_bytes(s, 40);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 50);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 313: { /* ID3D11SwitchToRef::SetUseRef */
        void *this = pick_this(s, right);
        if (this == right) s->reached[313]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 314: { /* ID3D11SwitchToRef::GetUseRef */
        void *this = pick_this(s, right);
        if (this == right) s->reached[314]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 315: { /* ID3D11Texture1D::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[315]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 32);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 32);
        free((void *)a0);
        break;
    }
    case 316: { /* ID3D11Texture2D::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[316]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 44);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 44);
        free((void *)a0);
        break;
    }
    case 317: { /* ID3D11Texture2D1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[317]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 48);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 48);
        free((void *)a0);
        break;
    }
    case 318: { /* ID3D11Texture3D::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[318]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 36);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 36);
        free((void *)a0);
        break;
    }
    case 319: { /* ID3D11Texture3D1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[319]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 40);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 40);
        free((void *)a0);
        break;
    }
    case 320: { /* ID3D11TracingDevice::SetShaderTrackingOptionsByType */
        void *this = pick_this(s, right);
        if (this == right) s->reached[320]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 321: { /* ID3D11TracingDevice::SetShaderTrackingOptions */
        void *this = pick_this(s, right);
        if (this == right) s->reached[321]++;
        typedef int32_t (*F)(void *, void *, uint32_t);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 322: { /* ID3D11UnorderedAccessView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[322]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 20);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 20);
        free((void *)a0);
        break;
    }
    case 323: { /* ID3D11UnorderedAccessView1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[323]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 324: { /* ID3D11VideoContext::GetDecoderBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[324]++;
        uint8_t *w2 = out_bytes_fixed(s, 4);
        uint8_t *w3 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, void *, int32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (int32_t)pick_value(s), w2, w3) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < 4; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        if (w3) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 325: { /* ID3D11VideoContext::ReleaseDecoderBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[325]++;
        typedef int32_t (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 326: { /* ID3D11VideoContext::DecoderBeginFrame */
        void *this = pick_this(s, right);
        if (this == right) s->reached[326]++;
        typedef int32_t (*F)(void *, void *, void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST_BYTES);
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 67, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 67) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 327: { /* ID3D11VideoContext::DecoderEndFrame */
        void *this = pick_this(s, right);
        if (this == right) s->reached[327]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 328: { /* ID3D11VideoContext::SubmitDecoderBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[328]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 329: { /* ID3D11VideoContext::DecoderExtension */
        void *this = pick_this(s, right);
        if (this == right) s->reached[329]++;
        typedef int32_t (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 330: { /* ID3D11VideoContext::VideoProcessorSetOutputTargetRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[330]++;
        typedef void (*F)(void *, void *, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 16);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 331: { /* ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[331]++;
        typedef void (*F)(void *, void *, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 16);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 332: { /* ID3D11VideoContext::VideoProcessorSetOutputColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[332]++;
        typedef void (*F)(void *, void *, const uint8_t *);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 4);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 333: { /* ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[333]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 334: { /* ID3D11VideoContext::VideoProcessorSetOutputConstriction */
        void *this = pick_this(s, right);
        if (this == right) s->reached[334]++;
        typedef void (*F)(void *, void *, int32_t, uint64_t);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (int32_t)pick_value(s), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 335: { /* ID3D11VideoContext::VideoProcessorSetOutputStereoMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[335]++;
        typedef void (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 336: { /* ID3D11VideoContext::VideoProcessorSetOutputExtension */
        void *this = pick_this(s, right);
        if (this == right) s->reached[336]++;
        typedef int32_t (*F)(void *, void *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 337: { /* ID3D11VideoContext::VideoProcessorGetOutputTargetRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[337]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 16);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 16);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 338: { /* ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[338]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 16);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 16);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 339: { /* ID3D11VideoContext::VideoProcessorGetOutputColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[339]++;
        typedef void (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 340: { /* ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[340]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 341: { /* ID3D11VideoContext::VideoProcessorGetOutputConstriction */
        void *this = pick_this(s, right);
        if (this == right) s->reached[341]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 8);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 8);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 342: { /* ID3D11VideoContext::VideoProcessorGetOutputStereoMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[342]++;
        typedef void (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 343: { /* ID3D11VideoContext::VideoProcessorGetOutputExtension */
        void *this = pick_this(s, right);
        if (this == right) s->reached[343]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = out_bytes(s, n2);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 344: { /* ID3D11VideoContext::VideoProcessorSetStreamFrameFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[344]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 345: { /* ID3D11VideoContext::VideoProcessorSetStreamColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[345]++;
        typedef void (*F)(void *, void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 4);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 346: { /* ID3D11VideoContext::VideoProcessorSetStreamOutputRate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[346]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint8_t *a4 = maybe_bytes(s, 8);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a4);
        break;
    }
    case 347: { /* ID3D11VideoContext::VideoProcessorSetStreamSourceRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[347]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint8_t *a3 = maybe_bytes(s, 16);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 348: { /* ID3D11VideoContext::VideoProcessorSetStreamDestRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[348]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint8_t *a3 = maybe_bytes(s, 16);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 349: { /* ID3D11VideoContext::VideoProcessorSetStreamAlpha */
        void *this = pick_this(s, right);
        if (this == right) s->reached[349]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, float);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        float a3 = (float)pick_float(s);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 350: { /* ID3D11VideoContext::VideoProcessorSetStreamPalette */
        void *this = pick_this(s, right);
        if (this == right) s->reached[350]++;
        typedef void (*F)(void *, void *, uint32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 4, MOST);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 351: { /* ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio */
        void *this = pick_this(s, right);
        if (this == right) s->reached[351]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint8_t *a3 = maybe_bytes(s, 8);
        uint8_t *a4 = maybe_bytes(s, 8);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 352: { /* ID3D11VideoContext::VideoProcessorSetStreamLumaKey */
        void *this = pick_this(s, right);
        if (this == right) s->reached[352]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, float, float);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        float a3 = (float)pick_float(s);
        float a4 = (float)pick_float(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 353: { /* ID3D11VideoContext::VideoProcessorSetStreamStereoFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[353]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, int32_t, int32_t, int32_t, int32_t, int32_t);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        int32_t a4 = (int32_t)pick_value(s);
        int32_t a5 = (int32_t)pick_value(s);
        int32_t a6 = (int32_t)pick_value(s);
        int32_t a7 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 354: { /* ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[354]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 355: { /* ID3D11VideoContext::VideoProcessorSetStreamFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[355]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, int32_t, int32_t);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        int32_t a4 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 356: { /* ID3D11VideoContext::VideoProcessorSetStreamExtension */
        void *this = pick_this(s, right);
        if (this == right) s->reached[356]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 357: { /* ID3D11VideoContext::VideoProcessorGetStreamFrameFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[357]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 358: { /* ID3D11VideoContext::VideoProcessorGetStreamColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[358]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[41]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 359: { /* ID3D11VideoContext::VideoProcessorGetStreamOutputRate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[359]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[42]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 8);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 8);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 360: { /* ID3D11VideoContext::VideoProcessorGetStreamSourceRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[360]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[43]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 16);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 16);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 361: { /* ID3D11VideoContext::VideoProcessorGetStreamDestRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[361]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[44]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 16);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 16);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 362: { /* ID3D11VideoContext::VideoProcessorGetStreamAlpha */
        void *this = pick_this(s, right);
        if (this == right) s->reached[362]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[45]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 363: { /* ID3D11VideoContext::VideoProcessorGetStreamPalette */
        void *this = pick_this(s, right);
        if (this == right) s->reached[363]++;
        typedef void (*F)(void *, void *, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[46]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = out_elements(s, n2, 4);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 364: { /* ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio */
        void *this = pick_this(s, right);
        if (this == right) s->reached[364]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[47]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 8);
        uint8_t *a4 = out_bytes_fixed(s, 8);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 8);
        if (ok && s->keep_mode) note_out(s, 4, a4, 8);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 365: { /* ID3D11VideoContext::VideoProcessorGetStreamLumaKey */
        void *this = pick_this(s, right);
        if (this == right) s->reached[365]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[48]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 366: { /* ID3D11VideoContext::VideoProcessorGetStreamStereoFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[366]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[49]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        uint8_t *a5 = out_bytes_fixed(s, 4);
        uint8_t *a6 = out_bytes_fixed(s, 4);
        uint8_t *a7 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        if (s->null_out == 7) { free((void *)a7); a7 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        if (ok && s->keep_mode) note_out(s, 5, a5, 4);
        if (ok && s->keep_mode) note_out(s, 6, a6, 4);
        if (ok && s->keep_mode) note_out(s, 7, a7, 4);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        free((void *)a5);
        free((void *)a6);
        free((void *)a7);
        break;
    }
    case 367: { /* ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[367]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[50]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 368: { /* ID3D11VideoContext::VideoProcessorGetStreamFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[368]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[51]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 369: { /* ID3D11VideoContext::VideoProcessorGetStreamExtension */
        void *this = pick_this(s, right);
        if (this == right) s->reached[369]++;
        typedef int32_t (*F)(void *, void *, uint32_t, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[52]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n3 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 16);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = out_bytes(s, n3);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 370: { /* ID3D11VideoContext::VideoProcessorBlt */
        void *this = pick_this(s, right);
        if (this == right) s->reached[370]++;
        typedef int32_t (*F)(void *, void *, void *, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[53]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 371: { /* ID3D11VideoContext::NegotiateCryptoSessionKeyExchange */
        void *this = pick_this(s, right);
        if (this == right) s->reached[371]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[54]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = out_bytes(s, n1);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 372: { /* ID3D11VideoContext::EncryptionBlt */
        void *this = pick_this(s, right);
        if (this == right) s->reached[372]++;
        typedef void (*F)(void *, void *, void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[55]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n3 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 54, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 54) : pick_object(s, 1);
        void *a2 = s->polite ? held_kind_polite(s, 54, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 54) : pick_object(s, 1);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = out_bytes(s, n3);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a4);
        break;
    }
    case 373: { /* ID3D11VideoContext::DecryptionBlt */
        void *this = pick_this(s, right);
        if (this == right) s->reached[373]++;
        typedef void (*F)(void *, void *, void *, void *, const uint8_t *, uint32_t, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[56]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n4 = pick_count_most(s, MOST_BYTES);
        uint64_t n6 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 54, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 54) : pick_object(s, 1);
        void *a2 = s->polite ? held_kind_polite(s, 54, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 54) : pick_object(s, 1);
        uint8_t *a3 = maybe_bytes(s, 12);
        uint32_t a4 = (uint32_t)n4;
        uint8_t *a5 = elements_most(s, n4, 1, MOST_BYTES);
        uint32_t a6 = (uint32_t)n6;
        uint8_t *a7 = out_bytes(s, n6);
        if (s->null_out == 7) { free((void *)a7); a7 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        free((void *)a5);
        free((void *)a7);
        break;
    }
    case 374: { /* ID3D11VideoContext::StartSessionKeyRefresh */
        void *this = pick_this(s, right);
        if (this == right) s->reached[374]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[57]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = out_bytes(s, n1);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 375: { /* ID3D11VideoContext::FinishSessionKeyRefresh */
        void *this = pick_this(s, right);
        if (this == right) s->reached[375]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[58]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 376: { /* ID3D11VideoContext::GetEncryptionBltKey */
        void *this = pick_this(s, right);
        if (this == right) s->reached[376]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[59]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = out_bytes(s, n1);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 377: { /* ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange */
        void *this = pick_this(s, right);
        if (this == right) s->reached[377]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[60]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 3, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 3) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = out_bytes(s, n1);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 378: { /* ID3D11VideoContext::QueryAuthenticatedChannel */
        void *this = pick_this(s, right);
        if (this == right) s->reached[378]++;
        typedef int32_t (*F)(void *, void *, uint32_t, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[61]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint64_t n3 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 3, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 3) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = out_bytes(s, n3);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 379: { /* ID3D11VideoContext::ConfigureAuthenticatedChannel */
        void *this = pick_this(s, right);
        if (this == right) s->reached[379]++;
        typedef int32_t (*F)(void *, void *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[62]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        void *a0 = s->polite ? held_kind_polite(s, 3, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 3) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        uint8_t *a3 = out_bytes_fixed(s, 48);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 48)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 48);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 380: { /* ID3D11VideoContext::VideoProcessorSetStreamRotation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[380]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, int32_t);
        F f = (F)((*(void ***)right)[63]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 381: { /* ID3D11VideoContext::VideoProcessorGetStreamRotation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[381]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[64]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 382: { /* ID3D11VideoContext1::SubmitDecoderBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[382]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[65]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 383: { /* ID3D11VideoContext1::GetDataForNewHardwareKey */
        void *this = pick_this(s, right);
        if (this == right) s->reached[383]++;
        typedef int32_t (*F)(void *, void *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[66]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        uint8_t *a3 = out_bytes_fixed(s, 8);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 8);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 384: { /* ID3D11VideoContext1::CheckCryptoSessionStatus */
        void *this = pick_this(s, right);
        if (this == right) s->reached[384]++;
        typedef int32_t (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[67]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 385: { /* ID3D11VideoContext1::DecoderEnableDownsampling */
        void *this = pick_this(s, right);
        if (this == right) s->reached[385]++;
        typedef int32_t (*F)(void *, void *, int32_t, const uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[68]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 16);
        uint32_t a3 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 386: { /* ID3D11VideoContext1::DecoderUpdateDownsampling */
        void *this = pick_this(s, right);
        if (this == right) s->reached[386]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *);
        F f = (F)((*(void ***)right)[69]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 16);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 387: { /* ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[387]++;
        typedef void (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[70]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 388: { /* ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[388]++;
        typedef void (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[71]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 389: { /* ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[389]++;
        typedef void (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[72]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 390: { /* ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[390]++;
        typedef void (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[73]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 391: { /* ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[391]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[74]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 392: { /* ID3D11VideoContext1::VideoProcessorSetStreamMirror */
        void *this = pick_this(s, right);
        if (this == right) s->reached[392]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, int32_t, int32_t);
        F f = (F)((*(void ***)right)[75]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        int32_t a4 = (int32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 393: { /* ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[393]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[76]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 394: { /* ID3D11VideoContext1::VideoProcessorGetStreamMirror */
        void *this = pick_this(s, right);
        if (this == right) s->reached[394]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[77]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 395: { /* ID3D11VideoContext1::VideoProcessorGetBehaviorHints */
        void *this = pick_this(s, right);
        if (this == right) s->reached[395]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint32_t, int32_t, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[78]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n4 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint32_t a4 = (uint32_t)n4;
        uint8_t *a5 = elements_most(s, n4, 16, MOST);
        uint8_t *a6 = out_bytes_fixed(s, 4);
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        if (s->null_out == 6 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a6) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a6, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 6, a6, 4);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 396: { /* ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[396]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[79]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST_BYTES);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 1, MOST_BYTES);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 397: { /* ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[397]++;
        typedef void (*F)(void *, void *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[80]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = out_bytes(s, n2);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 398: { /* ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[398]++;
        typedef void (*F)(void *, void *, uint32_t, int32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[81]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n3 = pick_count_most(s, MOST_BYTES);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = elements_most(s, n3, 1, MOST_BYTES);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a4);
        break;
    }
    case 399: { /* ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[399]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[82]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n3 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 71, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 71) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint32_t a3 = (uint32_t)n3;
        uint8_t *a4 = out_bytes(s, n3);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 400: { /* ID3D11VideoContext3::DecoderBeginFrame1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[400]++;
        typedef int32_t (*F)(void *, void *, void *, uint32_t, const uint8_t *, uint32_t, const uint8_t *, void *const *);
        F f = (F)((*(void ***)right)[83]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST_BYTES);
        uint64_t n4 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 66, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 66) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 67, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 67) : pick_object(s, 1);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 1, MOST_BYTES);
        uint32_t a4 = (uint32_t)n4;
        uint8_t *a5 = elements_most(s, n4, 4, MOST);
        void **a6 = (void **)elements(s, n4, sizeof(void *));
        if (a6) for (uint64_t i = 0; i < ROOM(s, n4, MOST); i++) a6[i] = s->limit_on ? held_kind_polite(s, 6, 1) : pick_object(s, 1);
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 401: { /* ID3D11VideoContext3::SubmitDecoderBuffers2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[401]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[84]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 402: { /* ID3D11VideoDecoder::GetCreationParameters */
        void *this = pick_this(s, right);
        if (this == right) s->reached[402]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 28);
        uint8_t *a1 = out_bytes_fixed(s, 100);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 28)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 100)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 28);
        if (ok && s->keep_mode) note_out(s, 1, a1, 100);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 403: { /* ID3D11VideoDecoder::GetDriverHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[403]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 404: { /* ID3D11VideoDecoderOutputView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[404]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 405: { /* ID3D11VideoDevice::CreateVideoDecoder */
        void *this = pick_this(s, right);
        if (this == right) s->reached[405]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        uint8_t *a1 = maybe_bytes(s, 100);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 66);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 406: { /* ID3D11VideoDevice::CreateVideoProcessor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[406]++;
        typedef int32_t (*F)(void *, void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 72, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 72) : pick_object(s, 1);
        uint32_t a1 = (uint32_t)pick_value(s);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 71);
        free((void *)a2);
        break;
    }
    case 407: { /* ID3D11VideoDevice::CreateAuthenticatedChannel */
        void *this = pick_this(s, right);
        if (this == right) s->reached[407]++;
        typedef int32_t (*F)(void *, int32_t, void **);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 3);
        free((void *)a1);
        break;
    }
    case 408: { /* ID3D11VideoDevice::CreateCryptoSession */
        void *this = pick_this(s, right);
        if (this == right) s->reached[408]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint8_t *a2 = maybe_bytes(s, 16);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 12);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 409: { /* ID3D11VideoDevice::CreateVideoDecoderOutputView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[409]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 67);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 410: { /* ID3D11VideoDevice::CreateVideoProcessorInputView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[410]++;
        typedef int32_t (*F)(void *, void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 72, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 72) : pick_object(s, 1);
        uint8_t *a2 = maybe_bytes(s, 16);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 74);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 411: { /* ID3D11VideoDevice::CreateVideoProcessorOutputView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[411]++;
        typedef int32_t (*F)(void *, void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 46, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 46) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 72, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 72) : pick_object(s, 1);
        uint8_t *a2 = maybe_bytes(s, 16);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 75);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 412: { /* ID3D11VideoDevice::CreateVideoProcessorEnumerator */
        void *this = pick_this(s, right);
        if (this == right) s->reached[412]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 40);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 72);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 413: { /* ID3D11VideoDevice::GetVideoDecoderProfileCount */
        void *this = pick_this(s, right);
        if (this == right) s->reached[413]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 414: { /* ID3D11VideoDevice::GetVideoDecoderProfile */
        void *this = pick_this(s, right);
        if (this == right) s->reached[414]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 16);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 16);
        free((void *)a1);
        break;
    }
    case 415: { /* ID3D11VideoDevice::CheckVideoDecoderFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[415]++;
        typedef int32_t (*F)(void *, const uint8_t *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 416: { /* ID3D11VideoDevice::GetVideoDecoderConfigCount */
        void *this = pick_this(s, right);
        if (this == right) s->reached[416]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 417: { /* ID3D11VideoDevice::GetVideoDecoderConfig */
        void *this = pick_this(s, right);
        if (this == right) s->reached[417]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 100);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 100)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 100);
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 418: { /* ID3D11VideoDevice::GetContentProtectionCaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[418]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint8_t *a2 = out_bytes_fixed(s, 24);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 24)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 24);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 419: { /* ID3D11VideoDevice::CheckCryptoKeyExchange */
        void *this = pick_this(s, right);
        if (this == right) s->reached[419]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint8_t *a3 = out_bytes_fixed(s, 16);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 16);
        free((void *)a0);
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 420: { /* ID3D11VideoDevice::SetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[420]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = maybe_bytes(s, 16);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 421: { /* ID3D11VideoDevice::SetPrivateDataInterface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[421]++;
        typedef int32_t (*F)(void *, const uint8_t *, void *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        void *a1 = pick_object(s, 0);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 422: { /* ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[422]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, const uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint8_t *a2 = maybe_bytes(s, 16);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 423: { /* ID3D11VideoDevice1::GetVideoDecoderCaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[423]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, uint32_t, const uint8_t *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint8_t *a3 = maybe_bytes(s, 8);
        uint32_t a4 = (uint32_t)pick_value(s);
        uint8_t *a5 = maybe_bytes(s, 16);
        uint8_t *a6 = out_bytes_fixed(s, 4);
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        if (s->null_out == 6 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a6) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a6, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 6, a6, 4);
        free((void *)a0);
        free((void *)a3);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 424: { /* ID3D11VideoDevice1::CheckVideoDecoderDownsampling */
        void *this = pick_this(s, right);
        if (this == right) s->reached[424]++;
        typedef int32_t (*F)(void *, const uint8_t *, int32_t, const uint8_t *, const uint8_t *, const uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 100);
        uint8_t *a3 = maybe_bytes(s, 8);
        uint8_t *a4 = maybe_bytes(s, 16);
        uint8_t *a5 = out_bytes_fixed(s, 4);
        uint8_t *a6 = out_bytes_fixed(s, 4);
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        if (s->null_out == 5 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 6 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a6) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a6, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 5, a5, 4);
        if (ok && s->keep_mode) note_out(s, 6, a6, 4);
        free((void *)a0);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 425: { /* ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters */
        void *this = pick_this(s, right);
        if (this == right) s->reached[425]++;
        typedef int32_t (*F)(void *, const uint8_t *, int32_t, const uint8_t *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 100);
        uint8_t *a3 = maybe_bytes(s, 8);
        uint8_t *a4 = out_bytes_fixed(s, 16);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 4, a4, 16);
        free((void *)a0);
        free((void *)a2);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 426: { /* ID3D11VideoDevice2::CheckFeatureSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[426]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes(s, n2);
        uint32_t a2 = (uint32_t)n2;
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 427: { /* ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT */
        void *this = pick_this(s, right);
        if (this == right) s->reached[427]++;
        typedef int32_t (*F)(void *, void *, int32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 12, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 12) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = out_bytes(s, n2);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a3);
        break;
    }
    case 428: { /* ID3D11VideoProcessor::GetContentDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[428]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 40);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 40);
        free((void *)a0);
        break;
    }
    case 429: { /* ID3D11VideoProcessor::GetRateConversionCaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[429]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 20);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 20);
        free((void *)a0);
        break;
    }
    case 430: { /* ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[430]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 40);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 40)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 40);
        free((void *)a0);
        break;
    }
    case 431: { /* ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[431]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 432: { /* ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[432]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 36);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 36)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 36);
        free((void *)a0);
        break;
    }
    case 433: { /* ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[433]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 20);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 20);
        free((void *)a1);
        break;
    }
    case 434: { /* ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate */
        void *this = pick_this(s, right);
        if (this == right) s->reached[434]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 20);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 20);
        free((void *)a2);
        break;
    }
    case 435: { /* ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange */
        void *this = pick_this(s, right);
        if (this == right) s->reached[435]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 16);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 16);
        free((void *)a1);
        break;
    }
    case 436: { /* ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[436]++;
        typedef int32_t (*F)(void *, int32_t, int32_t, int32_t, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint8_t *a4 = out_bytes_fixed(s, 4);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 4, a4, 4);
        free((void *)a4);
        break;
    }
    case 437: { /* ID3D11VideoProcessorInputView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[437]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 438: { /* ID3D11VideoProcessorOutputView::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[438]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 439: { /* ID3D11View::GetResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[439]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0);
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 440: { /* ID3DUserDefinedAnnotation::BeginEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[440]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 2);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 441: { /* ID3DUserDefinedAnnotation::EndEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[441]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 442: { /* ID3DUserDefinedAnnotation::SetMarker */
        void *this = pick_this(s, right);
        if (this == right) s->reached[442]++;
        typedef void (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = pick_text(s, 2);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 443: { /* ID3DUserDefinedAnnotation::GetStatus */
        void *this = pick_this(s, right);
        if (this == right) s->reached[443]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 444: { /* ID3D12CommandAllocator::Reset */
        void *this = pick_this(s, right);
        if (this == right) s->reached[444]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 445: { /* ID3D12CommandList::GetType */
        void *this = pick_this(s, right);
        if (this == right) s->reached[445]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        s->counted[REFUSED]++;
        break;
    }
    case 446: { /* ID3D12CommandQueue::UpdateTileMappings */
        void *this = pick_this(s, right);
        if (this == right) s->reached[446]++;
        typedef void (*F)(void *, void *, uint32_t, uint8_t *, uint8_t *, void *, uint32_t, uint8_t *, uint8_t *, uint8_t *, int32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (void *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 447: { /* ID3D12CommandQueue::CopyTileMappings */
        void *this = pick_this(s, right);
        if (this == right) s->reached[447]++;
        typedef void (*F)(void *, void *, uint8_t *, void *, uint8_t *, uint8_t *, int32_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 448: { /* ID3D12CommandQueue::ExecuteCommandLists */
        void *this = pick_this(s, right);
        if (this == right) s->reached[448]++;
        typedef void (*F)(void *, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 86, 1) : pick_object(s, 1);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 449: { /* ID3D12CommandQueue::SetMarker */
        void *this = pick_this(s, right);
        if (this == right) s->reached[449]++;
        typedef void (*F)(void *, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 450: { /* ID3D12CommandQueue::BeginEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[450]++;
        typedef void (*F)(void *, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 451: { /* ID3D12CommandQueue::EndEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[451]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        s->counted[REFUSED]++;
        break;
    }
    case 452: { /* ID3D12CommandQueue::Signal */
        void *this = pick_this(s, right);
        if (this == right) s->reached[452]++;
        typedef int32_t (*F)(void *, void *, uint64_t);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 85, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 85) : pick_object(s, 1);
        uint64_t a1 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 453: { /* ID3D12CommandQueue::Wait */
        void *this = pick_this(s, right);
        if (this == right) s->reached[453]++;
        typedef int32_t (*F)(void *, void *, uint64_t);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint64_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 454: { /* ID3D12CommandQueue::GetTimestampFrequency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[454]++;
        uint8_t *w0 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < 8; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 455: { /* ID3D12CommandQueue::GetClockCalibration */
        void *this = pick_this(s, right);
        if (this == right) s->reached[455]++;
        uint8_t *w0 = out_bytes_fixed(s, 8);
        uint8_t *w1 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0, w1) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < 8; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        if (w1) { for (uint64_t i = 0; i < 8; i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        s->counted[REFUSED]++;
        break;
    }
    case 456: { /* ID3D12CommandQueue::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[456]++;
        uint8_t *w0 = out_bytes_fixed(s, 16);
        typedef uint8_t * (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0);
        if (w0) { for (uint64_t i = 0; i < 16; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 457: { /* ID3D12DescriptorHeap::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[457]++;
        typedef uint8_t * (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 458: { /* ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart */
        void *this = pick_this(s, right);
        if (this == right) s->reached[458]++;
        typedef uint8_t *(*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *w0 = out_bytes_fixed(s, 8);
        uint8_t *returned = f(this, w0);
        s->counted[ANSWERED]++;
        if (returned != w0) s->counted[ANSWERED_WRONG]++;
        if (w0) {
            uint64_t value;
            memcpy(&value, w0, 8);
            if (value && (value < (1ull << 44) + 0u || (value - (1ull << 44) - 0u) % (1ull << 32))) s->counted[ANSWERED_WRONG]++;
            remember_start(s, value);
            free(w0);
        }
        break;
    }
    case 459: { /* ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart */
        void *this = pick_this(s, right);
        if (this == right) s->reached[459]++;
        typedef uint8_t *(*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *w0 = out_bytes_fixed(s, 8);
        uint8_t *returned = f(this, w0);
        s->counted[ANSWERED]++;
        if (returned != w0) s->counted[ANSWERED_WRONG]++;
        if (w0) {
            uint64_t value;
            memcpy(&value, w0, 8);
            if (value && (value < (1ull << 44) + 16u || (value - (1ull << 44) - 16u) % (1ull << 32))) s->counted[ANSWERED_WRONG]++;
            remember_start(s, value);
            free(w0);
        }
        break;
    }
    case 460: { /* ID3D12Device::GetNodeCount */
        void *this = pick_this(s, right);
        if (this == right) s->reached[460]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        s->counted[REFUSED]++;
        break;
    }
    case 461: { /* ID3D12Device::CreateCommandQueue */
        void *this = pick_this(s, right);
        if (this == right) s->reached[461]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 462: { /* ID3D12Device::CreateCommandAllocator */
        void *this = pick_this(s, right);
        if (this == right) s->reached[462]++;
        typedef int32_t (*F)(void *, int32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 463: { /* ID3D12Device::CreateGraphicsPipelineState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[463]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 656);
        if (a0) { void *object = s->limit_on ? held_kind_polite(s, 92, 1) : pick_object(s, 1); memcpy(a0 + 0, &object, sizeof object); }
        uint64_t a0_1_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_1 = elements_most(s, a0_1_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_1_n; memcpy(a0 + 16, &count, sizeof count); memcpy(a0 + 8, &a0_1, sizeof a0_1); }
        uint64_t a0_2_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_2 = elements_most(s, a0_2_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_2_n; memcpy(a0 + 32, &count, sizeof count); memcpy(a0 + 24, &a0_2, sizeof a0_2); }
        uint64_t a0_3_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_3 = elements_most(s, a0_3_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_3_n; memcpy(a0 + 48, &count, sizeof count); memcpy(a0 + 40, &a0_3, sizeof a0_3); }
        uint64_t a0_4_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_4 = elements_most(s, a0_4_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_4_n; memcpy(a0 + 64, &count, sizeof count); memcpy(a0 + 56, &a0_4, sizeof a0_4); }
        uint64_t a0_5_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_5 = elements_most(s, a0_5_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_5_n; memcpy(a0 + 80, &count, sizeof count); memcpy(a0 + 72, &a0_5, sizeof a0_5); }
        uint64_t a0_6_n = pick_count_most(s, MOST);
        uint8_t *a0_6 = elements_most(s, a0_6_n, 24, MOST);
        if (a0_6) for (uint64_t i = 0; i < ROOM(s, a0_6_n, MOST); i++) put_text(s, a0_6 + i * 24 + 8);
        if (a0) { uint32_t count = (uint32_t)a0_6_n; memcpy(a0 + 96, &count, sizeof count); memcpy(a0 + 88, &a0_6, sizeof a0_6); }
        uint64_t a0_7_n = pick_count_most(s, MOST);
        uint8_t *a0_7 = elements_most(s, a0_7_n, 4, MOST);
        if (a0) { uint32_t count = (uint32_t)a0_7_n; memcpy(a0 + 112, &count, sizeof count); memcpy(a0 + 104, &a0_7, sizeof a0_7); }
        uint64_t a0_8_n = pick_count_most(s, MOST);
        uint8_t *a0_8 = elements_most(s, a0_8_n, 32, MOST);
        if (a0_8) for (uint64_t i = 0; i < ROOM(s, a0_8_n, MOST); i++) put_text(s, a0_8 + i * 32 + 0);
        if (a0) { uint32_t count = (uint32_t)a0_8_n; memcpy(a0 + 560, &count, sizeof count); memcpy(a0 + 552, &a0_8, sizeof a0_8); }
        uint64_t a0_9_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_9 = elements_most(s, a0_9_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_9_n; memcpy(a0 + 640, &count, sizeof count); memcpy(a0 + 632, &a0_9, sizeof a0_9); }
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a0);
        free((void *)a0_1);
        free((void *)a0_2);
        free((void *)a0_3);
        free((void *)a0_4);
        free((void *)a0_5);
        free((void *)a0_6);
        free((void *)a0_7);
        free((void *)a0_8);
        free((void *)a0_9);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 464: { /* ID3D12Device::CreateComputePipelineState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[464]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 56);
        if (a0) { void *object = s->limit_on ? held_kind_polite(s, 92, 1) : pick_object(s, 1); memcpy(a0 + 0, &object, sizeof object); }
        uint64_t a0_1_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_1 = elements_most(s, a0_1_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_1_n; memcpy(a0 + 16, &count, sizeof count); memcpy(a0 + 8, &a0_1, sizeof a0_1); }
        uint64_t a0_2_n = pick_count_most(s, MOST_BYTES);
        uint8_t *a0_2 = elements_most(s, a0_2_n, 1, MOST_BYTES);
        if (a0) { uint64_t count = a0_2_n; memcpy(a0 + 40, &count, sizeof count); memcpy(a0 + 32, &a0_2, sizeof a0_2); }
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a0);
        free((void *)a0_1);
        free((void *)a0_2);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 465: { /* ID3D12Device::CreateCommandList */
        void *this = pick_this(s, right);
        if (this == right) s->reached[465]++;
        typedef int32_t (*F)(void *, uint32_t, int32_t, void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        void *a2 = s->polite ? held_kind_polite(s, 79, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 79) : pick_object(s, 1);
        void *a3 = s->polite ? held_kind_polite(s, 89, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 89) : pick_object(s, 1);
        int a4_interface = -1;
        uint8_t *a4 = pick_riid(s, &a4_interface);
        void **a5 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 5 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a5) adopt(s, ok ? *a5 : NULL, a4_interface);
        free((void *)a4);
        free((void *)a5);
        break;
    }
    case 466: { /* ID3D12Device::CheckFeatureSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[466]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (int32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 467: { /* ID3D12Device::CreateDescriptorHeap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[467]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 468: { /* ID3D12Device::GetDescriptorHandleIncrementSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[468]++;
        typedef uint32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t type = (int32_t)pick_value(s);
        uint32_t increment = f(this, type);
        s->counted[ANSWERED]++;
        if (increment != ((type >= 0 && type < 4) ? 32u : 0u) && !(increment == 0 && this != right)) s->counted[ANSWERED_WRONG]++;
        break;
    }
    case 469: { /* ID3D12Device::CreateRootSignature */
        void *this = pick_this(s, right);
        if (this == right) s->reached[469]++;
        typedef int32_t (*F)(void *, uint32_t, const uint8_t *, uintptr_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST_BYTES);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = elements_most(s, n2, 1, MOST_BYTES);
        uintptr_t a2 = (uintptr_t)n2;
        int a3_interface = -1;
        uint8_t *a3 = pick_riid(s, &a3_interface);
        void **a4 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a4) adopt(s, ok ? *a4 : NULL, a3_interface);
        free((void *)a1);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 470: { /* ID3D12Device::CreateConstantBufferView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[470]++;
        typedef void (*F)(void *, uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint8_t *)pick_object(s, 1), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 471: { /* ID3D12Device::CreateShaderResourceView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[471]++;
        typedef void (*F)(void *, void *, const uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 91, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 91) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 40);
        uint64_t a2 = (uint64_t)pick_descriptor(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 472: { /* ID3D12Device::CreateUnorderedAccessView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[472]++;
        typedef void (*F)(void *, void *, void *, uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 473: { /* ID3D12Device::CreateRenderTargetView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[473]++;
        typedef void (*F)(void *, void *, const uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 91, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 91) : pick_object(s, 1);
        uint8_t *a1 = maybe_bytes(s, 24);
        uint64_t a2 = (uint64_t)pick_descriptor(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 474: { /* ID3D12Device::CreateDepthStencilView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[474]++;
        typedef void (*F)(void *, void *, uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 475: { /* ID3D12Device::CreateSampler */
        void *this = pick_this(s, right);
        if (this == right) s->reached[475]++;
        typedef void (*F)(void *, uint8_t *, uint64_t);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint8_t *)pick_object(s, 1), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 476: { /* ID3D12Device::CopyDescriptors */
        void *this = pick_this(s, right);
        if (this == right) s->reached[476]++;
        typedef void (*F)(void *, uint32_t, uint8_t *, uint8_t *, uint32_t, uint8_t *, uint8_t *, int32_t);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 477: { /* ID3D12Device::CopyDescriptorsSimple */
        void *this = pick_this(s, right);
        if (this == right) s->reached[477]++;
        typedef void (*F)(void *, uint32_t, uint64_t, uint64_t, int32_t);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint64_t)pick_value(s), (uint64_t)pick_value(s), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 478: { /* ID3D12Device::GetResourceAllocationInfo */
        void *this = pick_this(s, right);
        if (this == right) s->reached[478]++;
        uint8_t *w0 = out_bytes_fixed(s, 16);
        typedef uint8_t * (*F)(void *, uint8_t *, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        if (w0) { for (uint64_t i = 0; i < 16; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 479: { /* ID3D12Device::GetCustomHeapProperties */
        void *this = pick_this(s, right);
        if (this == right) s->reached[479]++;
        uint8_t *w0 = out_bytes_fixed(s, 20);
        typedef uint8_t * (*F)(void *, uint8_t *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0, (uint32_t)pick_value(s), (int32_t)pick_value(s));
        if (w0) { for (uint64_t i = 0; i < 20; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 480: { /* ID3D12Device::CreateCommittedResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[480]++;
        typedef int32_t (*F)(void *, const uint8_t *, int32_t, const uint8_t *, int32_t, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 20);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 56);
        int32_t a3 = (int32_t)pick_value(s);
        uint8_t *a4 = maybe_bytes(s, 20);
        int a5_interface = -1;
        uint8_t *a5 = pick_riid(s, &a5_interface);
        void **a6 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5, a6);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a6) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a6, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a6) adopt(s, ok ? *a6 : NULL, a5_interface);
        free((void *)a0);
        free((void *)a2);
        free((void *)a4);
        free((void *)a5);
        free((void *)a6);
        break;
    }
    case 481: { /* ID3D12Device::CreateHeap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[481]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 482: { /* ID3D12Device::CreatePlacedResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[482]++;
        uint8_t *w6 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, void *, uint64_t, uint8_t *, int32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint64_t)pick_value(s), (uint8_t *)pick_object(s, 1), (int32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w6) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w6) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w6[i]) { s->counted[REFUSED_WRONG]++; break; } free(w6); }
        s->counted[REFUSED]++;
        break;
    }
    case 483: { /* ID3D12Device::CreateReservedResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[483]++;
        uint8_t *w4 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, int32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (int32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w4) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w4) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w4[i]) { s->counted[REFUSED_WRONG]++; break; } free(w4); }
        s->counted[REFUSED]++;
        break;
    }
    case 484: { /* ID3D12Device::CreateSharedHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[484]++;
        uint8_t *w4 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, void *, uint8_t *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (const uint8_t *)pick_object(s, 1), w4) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w4) { for (uint64_t i = 0; i < 8; i++) if (w4[i]) { s->counted[REFUSED_WRONG]++; break; } free(w4); }
        s->counted[REFUSED]++;
        break;
    }
    case 485: { /* ID3D12Device::OpenSharedHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[485]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uintptr_t)pick_value(s), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 486: { /* ID3D12Device::OpenSharedHandleByName */
        void *this = pick_this(s, right);
        if (this == right) s->reached[486]++;
        uint8_t *w2 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (const uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < 8; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 487: { /* ID3D12Device::MakeResident */
        void *this = pick_this(s, right);
        if (this == right) s->reached[487]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 488: { /* ID3D12Device::Evict */
        void *this = pick_this(s, right);
        if (this == right) s->reached[488]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 489: { /* ID3D12Device::CreateFence */
        void *this = pick_this(s, right);
        if (this == right) s->reached[489]++;
        typedef int32_t (*F)(void *, uint64_t, int32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int a2_interface = -1;
        uint8_t *a2 = pick_riid(s, &a2_interface);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, a2_interface);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 490: { /* ID3D12Device::GetDeviceRemovedReason */
        void *this = pick_this(s, right);
        if (this == right) s->reached[490]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 491: { /* ID3D12Device::GetCopyableFootprints */
        void *this = pick_this(s, right);
        if (this == right) s->reached[491]++;
        typedef void (*F)(void *, const uint8_t *, uint32_t, uint32_t, uint64_t, uint8_t *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        uint8_t *a0 = maybe_bytes(s, 56);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint64_t a3 = (uint64_t)pick_value(s);
        uint8_t *a4 = out_elements(s, n2, 32);
        uint8_t *a5 = out_elements(s, n2, 4);
        uint8_t *a6 = out_elements(s, n2, 8);
        uint8_t *a7 = out_bytes_fixed(s, 8);
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        if (s->null_out == 6) { free((void *)a6); a6 = NULL; }
        if (s->null_out == 7) { free((void *)a7); a7 = NULL; }
        (void)f(this, a0, a1, a2, a3, a4, a5, a6, a7);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 7, a7, 8);
        free((void *)a0);
        free((void *)a4);
        free((void *)a5);
        free((void *)a6);
        free((void *)a7);
        break;
    }
    case 492: { /* ID3D12Device::CreateQueryHeap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[492]++;
        typedef int32_t (*F)(void *, const uint8_t *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 12);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 493: { /* ID3D12Device::SetStablePowerState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[493]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (int32_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 494: { /* ID3D12Device::CreateCommandSignature */
        void *this = pick_this(s, right);
        if (this == right) s->reached[494]++;
        uint8_t *w3 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[41]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), w3) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w3) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 495: { /* ID3D12Device::GetResourceTiling */
        void *this = pick_this(s, right);
        if (this == right) s->reached[495]++;
        uint8_t *w1 = out_bytes_fixed(s, 4);
        uint8_t *w2 = out_bytes_fixed(s, 12);
        uint8_t *w3 = out_bytes_fixed(s, 12);
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *, uint8_t *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[42]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), w1, w2, w3, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        if (w1) { for (uint64_t i = 0; i < 4; i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        if (w2) { for (uint64_t i = 0; i < 12; i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        if (w3) { for (uint64_t i = 0; i < 12; i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 496: { /* ID3D12Device::GetAdapterLuid */
        void *this = pick_this(s, right);
        if (this == right) s->reached[496]++;
        uint8_t *w0 = out_bytes_fixed(s, 8);
        typedef uint8_t * (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[43]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, w0);
        if (w0) { for (uint64_t i = 0; i < 8; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 497: { /* ID3D12DeviceChild::GetDevice */
        void *this = pick_this(s, right);
        if (this == right) s->reached[497]++;
        uint8_t *w1 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), w1) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w1) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        s->counted[REFUSED]++;
        break;
    }
    case 498: { /* ID3D12Fence::GetCompletedValue */
        void *this = pick_this(s, right);
        if (this == right) s->reached[498]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 499: { /* ID3D12Fence::SetEventOnCompletion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[499]++;
        typedef int32_t (*F)(void *, uint64_t, uintptr_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 500: { /* ID3D12Fence::Signal */
        void *this = pick_this(s, right);
        if (this == right) s->reached[500]++;
        typedef int32_t (*F)(void *, uint64_t);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint64_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 501: { /* ID3D12GraphicsCommandList::Close */
        void *this = pick_this(s, right);
        if (this == right) s->reached[501]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 502: { /* ID3D12GraphicsCommandList::Reset */
        void *this = pick_this(s, right);
        if (this == right) s->reached[502]++;
        typedef int32_t (*F)(void *, void *, void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 79, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 79) : pick_object(s, 1);
        void *a1 = s->polite ? held_kind_polite(s, 89, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 89) : pick_object(s, 1);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 503: { /* ID3D12GraphicsCommandList::ClearState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[503]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 504: { /* ID3D12GraphicsCommandList::DrawInstanced */
        void *this = pick_this(s, right);
        if (this == right) s->reached[504]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 505: { /* ID3D12GraphicsCommandList::DrawIndexedInstanced */
        void *this = pick_this(s, right);
        if (this == right) s->reached[505]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 506: { /* ID3D12GraphicsCommandList::Dispatch */
        void *this = pick_this(s, right);
        if (this == right) s->reached[506]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 507: { /* ID3D12GraphicsCommandList::CopyBufferRegion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[507]++;
        typedef void (*F)(void *, void *, uint64_t, void *, uint64_t, uint64_t);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 91, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 91) : pick_object(s, 1);
        uint64_t a1 = (uint64_t)pick_value(s);
        void *a2 = s->polite ? held_kind_polite(s, 91, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 91) : pick_object(s, 1);
        uint64_t a3 = (uint64_t)pick_value(s);
        uint64_t a4 = (uint64_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 508: { /* ID3D12GraphicsCommandList::CopyTextureRegion */
        void *this = pick_this(s, right);
        if (this == right) s->reached[508]++;
        typedef void (*F)(void *, const uint8_t *, uint32_t, uint32_t, uint32_t, const uint8_t *, const uint8_t *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 48);
        if (a0) { void *object = s->limit_on ? held_kind_polite(s, 91, 1) : pick_object(s, 1); memcpy(a0 + 0, &object, sizeof object); }
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint8_t *a4 = maybe_bytes(s, 48);
        if (a4) { void *object = s->limit_on ? held_kind_polite(s, 91, 1) : pick_object(s, 1); memcpy(a4 + 0, &object, sizeof object); }
        uint8_t *a5 = maybe_bytes(s, 24);
        (void)f(this, a0, a1, a2, a3, a4, a5);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a4);
        free((void *)a5);
        break;
    }
    case 509: { /* ID3D12GraphicsCommandList::CopyResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[509]++;
        typedef void (*F)(void *, void *, void *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (void *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 510: { /* ID3D12GraphicsCommandList::CopyTiles */
        void *this = pick_this(s, right);
        if (this == right) s->reached[510]++;
        typedef void (*F)(void *, void *, uint8_t *, uint8_t *, void *, uint64_t, int32_t);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (void *)pick_object(s, 1), (uint64_t)pick_value(s), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 511: { /* ID3D12GraphicsCommandList::ResolveSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[511]++;
        typedef void (*F)(void *, void *, uint32_t, void *, uint32_t, int32_t);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (void *)pick_object(s, 1), (uint32_t)pick_value(s), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 512: { /* ID3D12GraphicsCommandList::IASetPrimitiveTopology */
        void *this = pick_this(s, right);
        if (this == right) s->reached[512]++;
        typedef void (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 513: { /* ID3D12GraphicsCommandList::RSSetViewports */
        void *this = pick_this(s, right);
        if (this == right) s->reached[513]++;
        typedef void (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 514: { /* ID3D12GraphicsCommandList::RSSetScissorRects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[514]++;
        typedef void (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 515: { /* ID3D12GraphicsCommandList::OMSetBlendFactor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[515]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 516: { /* ID3D12GraphicsCommandList::OMSetStencilRef */
        void *this = pick_this(s, right);
        if (this == right) s->reached[516]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 517: { /* ID3D12GraphicsCommandList::SetPipelineState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[517]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 89, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 89) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 518: { /* ID3D12GraphicsCommandList::ResourceBarrier */
        void *this = pick_this(s, right);
        if (this == right) s->reached[518]++;
        typedef void (*F)(void *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = elements_most(s, n0, 32, MOST);
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) {
            uint8_t *e = a1 + i * 32;
            if (!s->limit_on && below(s, 8) == 0) continue;
            static const int32_t picked[] = {0, 1, 2};
            int32_t pick = picked[below(s, 3)];
            memcpy(e + 0, &pick, sizeof pick);
            void *o;
            switch (pick) { case 0: o = s->limit_on ? NULL : pick_object(s, 1); memcpy(e + 8, &o, sizeof o); break; case 1: o = s->limit_on ? NULL : pick_object(s, 1); memcpy(e + 8, &o, sizeof o); o = s->limit_on ? NULL : pick_object(s, 1); memcpy(e + 16, &o, sizeof o); break; case 2: o = s->limit_on ? NULL : pick_object(s, 1); memcpy(e + 8, &o, sizeof o); break; }
        }
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 519: { /* ID3D12GraphicsCommandList::ExecuteBundle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[519]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 520: { /* ID3D12GraphicsCommandList::SetDescriptorHeaps */
        void *this = pick_this(s, right);
        if (this == right) s->reached[520]++;
        typedef void (*F)(void *, uint32_t, void *const *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 82, 1) : pick_object(s, 1);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 521: { /* ID3D12GraphicsCommandList::SetComputeRootSignature */
        void *this = pick_this(s, right);
        if (this == right) s->reached[521]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 92, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 92) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 522: { /* ID3D12GraphicsCommandList::SetGraphicsRootSignature */
        void *this = pick_this(s, right);
        if (this == right) s->reached[522]++;
        typedef void (*F)(void *, void *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 92, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 92) : pick_object(s, 1);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 523: { /* ID3D12GraphicsCommandList::SetComputeRootDescriptorTable */
        void *this = pick_this(s, right);
        if (this == right) s->reached[523]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 524: { /* ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable */
        void *this = pick_this(s, right);
        if (this == right) s->reached[524]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint64_t a1 = (uint64_t)pick_descriptor(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 525: { /* ID3D12GraphicsCommandList::SetComputeRoot32BitConstant */
        void *this = pick_this(s, right);
        if (this == right) s->reached[525]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 526: { /* ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant */
        void *this = pick_this(s, right);
        if (this == right) s->reached[526]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 527: { /* ID3D12GraphicsCommandList::SetComputeRoot32BitConstants */
        void *this = pick_this(s, right);
        if (this == right) s->reached[527]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 528: { /* ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants */
        void *this = pick_this(s, right);
        if (this == right) s->reached[528]++;
        typedef void (*F)(void *, uint32_t, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 529: { /* ID3D12GraphicsCommandList::SetComputeRootConstantBufferView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[529]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint64_t a1 = (uint64_t)pick_address(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 530: { /* ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[530]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint64_t a1 = (uint64_t)pick_address(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 531: { /* ID3D12GraphicsCommandList::SetComputeRootShaderResourceView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[531]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 532: { /* ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[532]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 533: { /* ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[533]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[41]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint64_t a1 = (uint64_t)pick_address(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 534: { /* ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[534]++;
        typedef void (*F)(void *, uint32_t, uint64_t);
        F f = (F)((*(void ***)right)[42]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 535: { /* ID3D12GraphicsCommandList::IASetIndexBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[535]++;
        typedef void (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[43]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        if (a0) { uint64_t value = pick_address(s); memcpy(a0 + 0, &value, 8); }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 536: { /* ID3D12GraphicsCommandList::IASetVertexBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[536]++;
        typedef void (*F)(void *, uint32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[44]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 16, MOST);
        if (a2 && s->limit_on) memset(a2, 0, ROOM(s, n1, MOST) * 16);
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) { uint64_t value = pick_address(s); memcpy(a2 + i * 16 + 0, &value, 8); }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 537: { /* ID3D12GraphicsCommandList::SOSetTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[537]++;
        typedef void (*F)(void *, uint32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[45]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 24, MOST);
        if (a2 && s->limit_on) memset(a2, 0, ROOM(s, n1, MOST) * 24);
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) { uint64_t value = pick_address(s); memcpy(a2 + i * 24 + 0, &value, 8); }
        if (a2) for (uint64_t i = 0; i < ROOM(s, n1, MOST); i++) { uint64_t value = pick_address(s); memcpy(a2 + i * 24 + 16, &value, 8); }
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 538: { /* ID3D12GraphicsCommandList::OMSetRenderTargets */
        void *this = pick_this(s, right);
        if (this == right) s->reached[538]++;
        typedef void (*F)(void *, uint32_t, const uint8_t *, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[46]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        int32_t a2 = (int32_t)below(s, 2);
        uint32_t a0 = (uint32_t)n0;
        uint64_t a1_n = a2 ? 1 : n0;
        uint8_t *a1 = elements(s, a1_n, 8);
        if (a1) for (uint64_t i = 0; i < ROOM(s, a1_n, MOST); i++) { uint64_t value = pick_descriptor(s); memcpy(a1 + i * 8, &value, 8); }
        uint8_t *a3 = below(s, 4) ? elements(s, 1, 8) : NULL;
        if (a3) { uint64_t value = pick_descriptor(s); memcpy(a3, &value, 8); }
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 539: { /* ID3D12GraphicsCommandList::ClearDepthStencilView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[539]++;
        typedef void (*F)(void *, uint64_t, int32_t, float, uint8_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[47]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint64_t)pick_value(s), (int32_t)pick_value(s), (float)pick_float(s), (uint8_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 540: { /* ID3D12GraphicsCommandList::ClearRenderTargetView */
        void *this = pick_this(s, right);
        if (this == right) s->reached[540]++;
        typedef void (*F)(void *, uint64_t, const uint8_t *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[48]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        uint64_t a0 = (uint64_t)pick_descriptor(s);
        uint8_t *a1 = maybe_bytes(s, 16);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 16, MOST);
        (void)f(this, a0, a1, a2, a3);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 541: { /* ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint */
        void *this = pick_this(s, right);
        if (this == right) s->reached[541]++;
        typedef void (*F)(void *, uint64_t, uint64_t, void *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[49]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint64_t)pick_value(s), (uint64_t)pick_value(s), (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 542: { /* ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat */
        void *this = pick_this(s, right);
        if (this == right) s->reached[542]++;
        typedef void (*F)(void *, uint64_t, uint64_t, void *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[50]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint64_t)pick_value(s), (uint64_t)pick_value(s), (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 543: { /* ID3D12GraphicsCommandList::DiscardResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[543]++;
        typedef void (*F)(void *, void *, uint8_t *);
        F f = (F)((*(void ***)right)[51]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 544: { /* ID3D12GraphicsCommandList::BeginQuery */
        void *this = pick_this(s, right);
        if (this == right) s->reached[544]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[52]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 90, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 90) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 545: { /* ID3D12GraphicsCommandList::EndQuery */
        void *this = pick_this(s, right);
        if (this == right) s->reached[545]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[53]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 90, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 90) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        (void)f(this, a0, a1, a2);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 546: { /* ID3D12GraphicsCommandList::ResolveQueryData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[546]++;
        typedef void (*F)(void *, void *, int32_t, uint32_t, uint32_t, void *, uint64_t);
        F f = (F)((*(void ***)right)[54]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 90, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 90) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        void *a4 = s->polite ? held_kind_polite(s, 91, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 91) : pick_object(s, 1);
        uint64_t a5 = (uint64_t)pick_value(s);
        (void)f(this, a0, a1, a2, a3, a4, a5);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 547: { /* ID3D12GraphicsCommandList::SetPredication */
        void *this = pick_this(s, right);
        if (this == right) s->reached[547]++;
        typedef void (*F)(void *, void *, uint64_t, int32_t);
        F f = (F)((*(void ***)right)[55]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint64_t)pick_value(s), (int32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 548: { /* ID3D12GraphicsCommandList::SetMarker */
        void *this = pick_this(s, right);
        if (this == right) s->reached[548]++;
        typedef void (*F)(void *, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[56]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 549: { /* ID3D12GraphicsCommandList::BeginEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[549]++;
        typedef void (*F)(void *, uint32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[57]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 550: { /* ID3D12GraphicsCommandList::EndEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[550]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[58]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        s->counted[REFUSED]++;
        break;
    }
    case 551: { /* ID3D12GraphicsCommandList::ExecuteIndirect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[551]++;
        typedef void (*F)(void *, void *, uint32_t, void *, uint64_t, void *, uint64_t);
        F f = (F)((*(void ***)right)[59]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (void *)pick_object(s, 1), (uint32_t)pick_value(s), (void *)pick_object(s, 1), (uint64_t)pick_value(s), (void *)pick_object(s, 1), (uint64_t)pick_value(s));
        s->counted[REFUSED]++;
        break;
    }
    case 552: { /* ID3D12Object::GetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[552]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 553: { /* ID3D12Object::SetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[553]++;
        typedef int32_t (*F)(void *, uint8_t *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 554: { /* ID3D12Object::SetPrivateDataInterface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[554]++;
        typedef int32_t (*F)(void *, uint8_t *, void *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (void *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 555: { /* ID3D12Object::SetName */
        void *this = pick_this(s, right);
        if (this == right) s->reached[555]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (const uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 556: { /* ID3D12PipelineState::GetCachedBlob */
        void *this = pick_this(s, right);
        if (this == right) s->reached[556]++;
        uint8_t *w0 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 557: { /* ID3D12Resource::Map */
        void *this = pick_this(s, right);
        if (this == right) s->reached[557]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 558: { /* ID3D12Resource::Unmap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[558]++;
        typedef void (*F)(void *, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1));
        s->counted[REFUSED]++;
        break;
    }
    case 559: { /* ID3D12Resource::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[559]++;
        typedef uint8_t * (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 56);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 56);
        free((void *)a0);
        break;
    }
    case 560: { /* ID3D12Resource::GetGPUVirtualAddress */
        void *this = pick_this(s, right);
        if (this == right) s->reached[560]++;
        typedef uint64_t (*F)(void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t address = f(this);
        s->counted[ANSWERED]++;
        if (address && (address < (1ull << 32) || address % (1ull << 16))) s->counted[ANSWERED_WRONG]++;
        remember_address(s, address);
        break;
    }
    case 561: { /* ID3D12Resource::WriteToSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[561]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint32_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 562: { /* ID3D12Resource::ReadFromSubresource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[562]++;
        typedef int32_t (*F)(void *, uint8_t *, uint32_t, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 563: { /* ID3D12Resource::GetHeapProperties */
        void *this = pick_this(s, right);
        if (this == right) s->reached[563]++;
        uint8_t *w0 = out_bytes_fixed(s, 20);
        uint8_t *w1 = out_bytes_fixed(s, 4);
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0, w1) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < 20; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        if (w1) { for (uint64_t i = 0; i < 4; i++) if (w1[i]) { s->counted[REFUSED_WRONG]++; break; } free(w1); }
        s->counted[REFUSED]++;
        break;
    }
    case 564: { /* IDXGIAdapter::EnumOutputs */
        void *this = pick_this(s, right);
        if (this == right) s->reached[564]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 120);
        free((void *)a1);
        break;
    }
    case 565: { /* IDXGIAdapter::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[565]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 304);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 304)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 304);
        free((void *)a0);
        break;
    }
    case 566: { /* IDXGIAdapter::CheckInterfaceSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[566]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        uint8_t *a1 = out_bytes_fixed(s, 8);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 8);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 567: { /* IDXGIAdapter1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[567]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 312);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 312)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 312);
        free((void *)a0);
        break;
    }
    case 568: { /* IDXGIAdapter2::GetDesc2 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[568]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 320);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 320)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 320);
        free((void *)a0);
        break;
    }
    case 569: { /* IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[569]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 570: { /* IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus */
        void *this = pick_this(s, right);
        if (this == right) s->reached[570]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 571: { /* IDXGIAdapter3::QueryVideoMemoryInfo */
        void *this = pick_this(s, right);
        if (this == right) s->reached[571]++;
        typedef int32_t (*F)(void *, uint32_t, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 32);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 32)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 32);
        free((void *)a2);
        break;
    }
    case 572: { /* IDXGIAdapter3::SetVideoMemoryReservation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[572]++;
        typedef int32_t (*F)(void *, uint32_t, int32_t, uint64_t);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        uint64_t a2 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 573: { /* IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[573]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 574: { /* IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification */
        void *this = pick_this(s, right);
        if (this == right) s->reached[574]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 575: { /* IDXGIAdapter4::GetDesc3 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[575]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 320);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 320)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 320);
        free((void *)a0);
        break;
    }
    case 576: { /* IDXGIDebug::ReportLiveObjects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[576]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 577: { /* IDXGIDebug1::EnableLeakTrackingForThread */
        void *this = pick_this(s, right);
        if (this == right) s->reached[577]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 578: { /* IDXGIDebug1::DisableLeakTrackingForThread */
        void *this = pick_this(s, right);
        if (this == right) s->reached[578]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 579: { /* IDXGIDebug1::IsLeakTrackingEnabledForThread */
        void *this = pick_this(s, right);
        if (this == right) s->reached[579]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 580: { /* IDXGIDecodeSwapChain::PresentBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[580]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 581: { /* IDXGIDecodeSwapChain::SetSourceRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[581]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 582: { /* IDXGIDecodeSwapChain::SetTargetRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[582]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 583: { /* IDXGIDecodeSwapChain::SetDestSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[583]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 584: { /* IDXGIDecodeSwapChain::GetSourceRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[584]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 585: { /* IDXGIDecodeSwapChain::GetTargetRect */
        void *this = pick_this(s, right);
        if (this == right) s->reached[585]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 586: { /* IDXGIDecodeSwapChain::GetDestSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[586]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 587: { /* IDXGIDecodeSwapChain::SetColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[587]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 588: { /* IDXGIDecodeSwapChain::GetColorSpace */
        void *this = pick_this(s, right);
        if (this == right) s->reached[588]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 589: { /* IDXGIDevice::GetAdapter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[589]++;
        typedef int32_t (*F)(void *, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a0) adopt(s, ok ? *a0 : NULL, 93);
        free((void *)a0);
        break;
    }
    case 590: { /* IDXGIDevice::CreateSurface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[590]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, uint32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST);
        uint8_t *a0 = maybe_bytes(s, 20);
        uint32_t a1 = (uint32_t)n1;
        uint32_t a2 = (uint32_t)pick_value(s);
        uint8_t *a3 = maybe_bytes(s, 8);
        void **a4 = (void **)out_elements(s, n1, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (a4 && n1 <= MOST) for (uint64_t i = 0; i < n1; i++) adopt(s, ok ? a4[i] : NULL, 130);
        free((void *)a0);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 591: { /* IDXGIDevice::QueryResourceResidency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[591]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 592: { /* IDXGIDevice::SetGPUThreadPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[592]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 593: { /* IDXGIDevice::GetGPUThreadPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[593]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 594: { /* IDXGIDevice1::SetMaximumFrameLatency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[594]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 595: { /* IDXGIDevice1::GetMaximumFrameLatency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[595]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 596: { /* IDXGIDevice2::OfferResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[596]++;
        typedef int32_t (*F)(void *, uint32_t, void *const *, int32_t);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 128, 1) : pick_object(s, 1);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 597: { /* IDXGIDevice2::ReclaimResources */
        void *this = pick_this(s, right);
        if (this == right) s->reached[597]++;
        typedef int32_t (*F)(void *, uint32_t, void *const *, uint8_t *);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 128, 1) : pick_object(s, 1);
        uint8_t *a2 = out_elements(s, n0, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 598: { /* IDXGIDevice2::EnqueueSetEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[598]++;
        typedef int32_t (*F)(void *, uintptr_t);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 599: { /* IDXGIDevice3::Trim */
        void *this = pick_this(s, right);
        if (this == right) s->reached[599]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 600: { /* IDXGIDevice4::OfferResources1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[600]++;
        typedef int32_t (*F)(void *, uint32_t, void *const *, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 128, 1) : pick_object(s, 1);
        int32_t a2 = (int32_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 601: { /* IDXGIDevice4::ReclaimResources1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[601]++;
        typedef int32_t (*F)(void *, uint32_t, void *const *, uint8_t *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        void **a1 = (void **)elements(s, n0, sizeof(void *));
        if (a1) for (uint64_t i = 0; i < ROOM(s, n0, MOST); i++) a1[i] = s->limit_on ? held_kind_polite(s, 128, 1) : pick_object(s, 1);
        uint8_t *a2 = out_elements(s, n0, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 602: { /* IDXGIDeviceSubObject::GetDevice */
        void *this = pick_this(s, right);
        if (this == right) s->reached[602]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 603: { /* IDXGIDisplayControl::IsStereoEnabled */
        void *this = pick_this(s, right);
        if (this == right) s->reached[603]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 604: { /* IDXGIDisplayControl::SetStereoEnabled */
        void *this = pick_this(s, right);
        if (this == right) s->reached[604]++;
        typedef void (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 605: { /* IDXGIFactory::EnumAdapters */
        void *this = pick_this(s, right);
        if (this == right) s->reached[605]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 93);
        free((void *)a1);
        break;
    }
    case 606: { /* IDXGIFactory::MakeWindowAssociation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[606]++;
        typedef int32_t (*F)(void *, uintptr_t, uint32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 607: { /* IDXGIFactory::GetWindowAssociation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[607]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 608: { /* IDXGIFactory::CreateSwapChain */
        void *this = pick_this(s, right);
        if (this == right) s->reached[608]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uint8_t *a1 = maybe_bytes(s, 72);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, 133);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 609: { /* IDXGIFactory::CreateSoftwareAdapter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[609]++;
        typedef int32_t (*F)(void *, uintptr_t, void **);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 93);
        free((void *)a1);
        break;
    }
    case 610: { /* IDXGIFactory1::EnumAdapters1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[610]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 94);
        free((void *)a1);
        break;
    }
    case 611: { /* IDXGIFactory1::IsCurrent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[611]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 612: { /* IDXGIFactory2::IsWindowedStereoEnabled */
        void *this = pick_this(s, right);
        if (this == right) s->reached[612]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 613: { /* IDXGIFactory2::CreateSwapChainForHwnd */
        void *this = pick_this(s, right);
        if (this == right) s->reached[613]++;
        typedef int32_t (*F)(void *, void *, uintptr_t, const uint8_t *, const uint8_t *, void *, void **);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 48);
        uint8_t *a3 = maybe_bytes(s, 20);
        void *a4 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        void **a5 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5);
        int ok = st >= 0;
        if (s->null_out == 5 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a5) adopt(s, ok ? *a5 : NULL, 134);
        free((void *)a2);
        free((void *)a3);
        free((void *)a5);
        break;
    }
    case 614: { /* IDXGIFactory2::CreateSwapChainForCoreWindow */
        void *this = pick_this(s, right);
        if (this == right) s->reached[614]++;
        typedef int32_t (*F)(void *, void *, void *, const uint8_t *, void *, void **);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        void *a1 = pick_object(s, 0);
        uint8_t *a2 = maybe_bytes(s, 48);
        void *a3 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        void **a4 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a4) adopt(s, ok ? *a4 : NULL, 134);
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 615: { /* IDXGIFactory2::GetSharedResourceAdapterLuid */
        void *this = pick_this(s, right);
        if (this == right) s->reached[615]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 8);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 8);
        free((void *)a1);
        break;
    }
    case 616: { /* IDXGIFactory2::RegisterStereoStatusWindow */
        void *this = pick_this(s, right);
        if (this == right) s->reached[616]++;
        typedef int32_t (*F)(void *, uintptr_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 617: { /* IDXGIFactory2::RegisterStereoStatusEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[617]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 618: { /* IDXGIFactory2::UnregisterStereoStatus */
        void *this = pick_this(s, right);
        if (this == right) s->reached[618]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 619: { /* IDXGIFactory2::RegisterOcclusionStatusWindow */
        void *this = pick_this(s, right);
        if (this == right) s->reached[619]++;
        typedef int32_t (*F)(void *, uintptr_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 620: { /* IDXGIFactory2::RegisterOcclusionStatusEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[620]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 621: { /* IDXGIFactory2::UnregisterOcclusionStatus */
        void *this = pick_this(s, right);
        if (this == right) s->reached[621]++;
        typedef void (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 622: { /* IDXGIFactory2::CreateSwapChainForComposition */
        void *this = pick_this(s, right);
        if (this == right) s->reached[622]++;
        typedef int32_t (*F)(void *, void *, const uint8_t *, void *, void **);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uint8_t *a1 = maybe_bytes(s, 48);
        void *a2 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, 134);
        free((void *)a1);
        free((void *)a3);
        break;
    }
    case 623: { /* IDXGIFactory3::GetCreationFlags */
        void *this = pick_this(s, right);
        if (this == right) s->reached[623]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 624: { /* IDXGIFactory4::EnumAdapterByLuid */
        void *this = pick_this(s, right);
        if (this == right) s->reached[624]++;
        uint8_t *w2 = out_bytes_fixed(s, sizeof(void *));
        typedef int32_t (*F)(void *, uint64_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint64_t)pick_value(s), (uint8_t *)pick_object(s, 1), w2) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w2) { for (uint64_t i = 0; i < sizeof(void *); i++) if (w2[i]) { s->counted[REFUSED_WRONG]++; break; } free(w2); }
        s->counted[REFUSED]++;
        break;
    }
    case 625: { /* IDXGIFactory4::EnumWarpAdapter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[625]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 626: { /* IDXGIFactory5::CheckFeatureSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[626]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes(s, n2);
        uint32_t a2 = (uint32_t)n2;
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 627: { /* IDXGIFactory6::EnumAdapterByGpuPreference */
        void *this = pick_this(s, right);
        if (this == right) s->reached[627]++;
        typedef int32_t (*F)(void *, uint32_t, int32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        int a2_interface = -1;
        uint8_t *a2 = pick_riid(s, &a2_interface);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, a2_interface);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 628: { /* IDXGIFactory7::RegisterAdaptersChangedEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[628]++;
        typedef int32_t (*F)(void *, uintptr_t, uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uintptr_t a0 = (uintptr_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 629: { /* IDXGIFactory7::UnregisterAdaptersChangedEvent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[629]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 630: { /* IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[630]++;
        typedef int32_t (*F)(void *, void *, uintptr_t, const uint8_t *, void *, void **);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 48);
        void *a3 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        void **a4 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a4) adopt(s, ok ? *a4 : NULL, 134);
        free((void *)a2);
        free((void *)a4);
        break;
    }
    case 631: { /* IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[631]++;
        typedef int32_t (*F)(void *, void *, uintptr_t, const uint8_t *, void *, void *, void **);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        uintptr_t a1 = (uintptr_t)pick_value(s);
        uint8_t *a2 = maybe_bytes(s, 4);
        void *a3 = s->polite ? held_kind_polite(s, 128, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 128) : pick_object(s, 1);
        void *a4 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        void **a5 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 5) { free((void *)a5); a5 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4, a5);
        int ok = st >= 0;
        if (s->null_out == 5 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a5) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a5, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a5) adopt(s, ok ? *a5 : NULL, 100);
        free((void *)a2);
        free((void *)a5);
        break;
    }
    case 632: { /* IDXGIInfoQueue::SetMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[632]++;
        typedef int32_t (*F)(void *, GuidAbi, uint64_t);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        uint64_t a1 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 633: { /* IDXGIInfoQueue::ClearStoredMessages */
        void *this = pick_this(s, right);
        if (this == right) s->reached[633]++;
        typedef void (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 634: { /* IDXGIInfoQueue::GetMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[634]++;
        typedef int32_t (*F)(void *, GuidAbi, uint64_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint64_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 635: { /* IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters */
        void *this = pick_this(s, right);
        if (this == right) s->reached[635]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 636: { /* IDXGIInfoQueue::GetNumStoredMessages */
        void *this = pick_this(s, right);
        if (this == right) s->reached[636]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 637: { /* IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[637]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 638: { /* IDXGIInfoQueue::GetMessageCountLimit */
        void *this = pick_this(s, right);
        if (this == right) s->reached[638]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 639: { /* IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[639]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 640: { /* IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[640]++;
        typedef uint64_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 641: { /* IDXGIInfoQueue::AddStorageFilterEntries */
        void *this = pick_this(s, right);
        if (this == right) s->reached[641]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 642: { /* IDXGIInfoQueue::GetStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[642]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 643: { /* IDXGIInfoQueue::ClearStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[643]++;
        typedef void (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 644: { /* IDXGIInfoQueue::PushEmptyStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[644]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 645: { /* IDXGIInfoQueue::PushDenyAllStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[645]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 646: { /* IDXGIInfoQueue::PushCopyOfStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[646]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 647: { /* IDXGIInfoQueue::PushStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[647]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 648: { /* IDXGIInfoQueue::PopStorageFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[648]++;
        typedef void (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 649: { /* IDXGIInfoQueue::GetStorageFilterStackSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[649]++;
        typedef uint32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 650: { /* IDXGIInfoQueue::AddRetrievalFilterEntries */
        void *this = pick_this(s, right);
        if (this == right) s->reached[650]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 651: { /* IDXGIInfoQueue::GetRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[651]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 652: { /* IDXGIInfoQueue::ClearRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[652]++;
        typedef void (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 653: { /* IDXGIInfoQueue::PushEmptyRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[653]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 654: { /* IDXGIInfoQueue::PushDenyAllRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[654]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 655: { /* IDXGIInfoQueue::PushCopyOfRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[655]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 656: { /* IDXGIInfoQueue::PushRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[656]++;
        typedef int32_t (*F)(void *, GuidAbi, uint8_t *);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, pick_guid(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 657: { /* IDXGIInfoQueue::PopRetrievalFilter */
        void *this = pick_this(s, right);
        if (this == right) s->reached[657]++;
        typedef void (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 658: { /* IDXGIInfoQueue::GetRetrievalFilterStackSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[658]++;
        typedef uint32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 659: { /* IDXGIInfoQueue::AddMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[659]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t, int32_t, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint8_t *a4 = pick_text(s, 1);
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a4);
        break;
    }
    case 660: { /* IDXGIInfoQueue::AddApplicationMessage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[660]++;
        typedef int32_t (*F)(void *, int32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = pick_text(s, 1);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a1);
        break;
    }
    case 661: { /* IDXGIInfoQueue::SetBreakOnCategory */
        void *this = pick_this(s, right);
        if (this == right) s->reached[661]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t, int32_t);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 662: { /* IDXGIInfoQueue::SetBreakOnSeverity */
        void *this = pick_this(s, right);
        if (this == right) s->reached[662]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t, int32_t);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 663: { /* IDXGIInfoQueue::SetBreakOnID */
        void *this = pick_this(s, right);
        if (this == right) s->reached[663]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t, int32_t);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t a2 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 664: { /* IDXGIInfoQueue::GetBreakOnCategory */
        void *this = pick_this(s, right);
        if (this == right) s->reached[664]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 665: { /* IDXGIInfoQueue::GetBreakOnSeverity */
        void *this = pick_this(s, right);
        if (this == right) s->reached[665]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 666: { /* IDXGIInfoQueue::GetBreakOnID */
        void *this = pick_this(s, right);
        if (this == right) s->reached[666]++;
        typedef int32_t (*F)(void *, GuidAbi, int32_t);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 667: { /* IDXGIInfoQueue::SetMuteDebugOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[667]++;
        typedef void (*F)(void *, GuidAbi, int32_t);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        int32_t a1 = (int32_t)pick_value(s);
        (void)f(this, a0, a1);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 668: { /* IDXGIInfoQueue::GetMuteDebugOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[668]++;
        typedef int32_t (*F)(void *, GuidAbi);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        GuidAbi a0 = pick_guid(s);
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 669: { /* IDXGIKeyedMutex::AcquireSync */
        void *this = pick_this(s, right);
        if (this == right) s->reached[669]++;
        typedef int32_t (*F)(void *, uint64_t, uint32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 670: { /* IDXGIKeyedMutex::ReleaseSync */
        void *this = pick_this(s, right);
        if (this == right) s->reached[670]++;
        typedef int32_t (*F)(void *, uint64_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t a0 = (uint64_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 671: { /* IDXGIObject::SetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[671]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        uint8_t *a0 = maybe_bytes(s, 16);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        free((void *)a2);
        break;
    }
    case 672: { /* IDXGIObject::SetPrivateDataInterface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[672]++;
        typedef int32_t (*F)(void *, const uint8_t *, void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        void *a1 = pick_object(s, 0);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 673: { /* IDXGIObject::GetPrivateData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[673]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 674: { /* IDXGIObject::GetParent */
        void *this = pick_this(s, right);
        if (this == right) s->reached[674]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 675: { /* IDXGIOutput::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[675]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 96);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 96)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 96);
        free((void *)a0);
        break;
    }
    case 676: { /* IDXGIOutput::GetDisplayModeList */
        void *this = pick_this(s, right);
        if (this == right) s->reached[676]++;
        typedef int32_t (*F)(void *, int32_t, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        int32_t a0 = (int32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = (uint8_t *)count_cell(s, n2);
        uint8_t *a3 = out_elements(s, n2, 28);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(uint32_t))) s->counted[FAILED_OUT_WRONG]++; }
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 677: { /* IDXGIOutput::FindClosestMatchingMode */
        void *this = pick_this(s, right);
        if (this == right) s->reached[677]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint8_t *, void *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        uint8_t *a1 = out_bytes_fixed(s, 28);
        void *a2 = pick_object(s, 0);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 28)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 28);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 678: { /* IDXGIOutput::WaitForVBlank */
        void *this = pick_this(s, right);
        if (this == right) s->reached[678]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 679: { /* IDXGIOutput::TakeOwnership */
        void *this = pick_this(s, right);
        if (this == right) s->reached[679]++;
        typedef int32_t (*F)(void *, void *, int32_t);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        int32_t a1 = (int32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 680: { /* IDXGIOutput::ReleaseOwnership */
        void *this = pick_this(s, right);
        if (this == right) s->reached[680]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 681: { /* IDXGIOutput::GetGammaControlCapabilities */
        void *this = pick_this(s, right);
        if (this == right) s->reached[681]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4116);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4116)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4116);
        free((void *)a0);
        break;
    }
    case 682: { /* IDXGIOutput::SetGammaControl */
        void *this = pick_this(s, right);
        if (this == right) s->reached[682]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 12324);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 683: { /* IDXGIOutput::GetGammaControl */
        void *this = pick_this(s, right);
        if (this == right) s->reached[683]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 12324);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 12324)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 12324);
        free((void *)a0);
        break;
    }
    case 684: { /* IDXGIOutput::SetDisplaySurface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[684]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 130, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 130) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 685: { /* IDXGIOutput::GetDisplaySurfaceData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[685]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 130, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 130) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 686: { /* IDXGIOutput::GetFrameStatistics */
        void *this = pick_this(s, right);
        if (this == right) s->reached[686]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 32);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 32)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 32);
        free((void *)a0);
        break;
    }
    case 687: { /* IDXGIOutput1::GetDisplayModeList1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[687]++;
        typedef int32_t (*F)(void *, int32_t, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        int32_t a0 = (int32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint8_t *a2 = (uint8_t *)count_cell(s, n2);
        uint8_t *a3 = out_elements(s, n2, 32);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(uint32_t))) s->counted[FAILED_OUT_WRONG]++; }
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 688: { /* IDXGIOutput1::FindClosestMatchingMode1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[688]++;
        typedef int32_t (*F)(void *, const uint8_t *, uint8_t *, void *);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 32);
        uint8_t *a1 = out_bytes_fixed(s, 32);
        void *a2 = pick_object(s, 0);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 32)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 32);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 689: { /* IDXGIOutput1::GetDisplaySurfaceData1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[689]++;
        typedef int32_t (*F)(void *, void *);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = s->polite ? held_kind_polite(s, 128, 0) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 128) : pick_object(s, 1);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 690: { /* IDXGIOutput1::DuplicateOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[690]++;
        typedef int32_t (*F)(void *, void *, void **);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 127);
        free((void *)a1);
        break;
    }
    case 691: { /* IDXGIOutput2::SupportsOverlays */
        void *this = pick_this(s, right);
        if (this == right) s->reached[691]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 692: { /* IDXGIOutput3::CheckOverlaySupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[692]++;
        typedef int32_t (*F)(void *, int32_t, void *, uint8_t *);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        void *a1 = pick_object(s, 0);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a2);
        break;
    }
    case 693: { /* IDXGIOutput4::CheckOverlayColorSpaceSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[693]++;
        typedef int32_t (*F)(void *, int32_t, int32_t, void *, uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t a1 = (int32_t)pick_value(s);
        void *a2 = pick_object(s, 0);
        uint8_t *a3 = out_bytes_fixed(s, 4);
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 3, a3, 4);
        free((void *)a3);
        break;
    }
    case 694: { /* IDXGIOutput5::DuplicateOutput1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[694]++;
        typedef int32_t (*F)(void *, void *, uint32_t, uint32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n2 = pick_count_most(s, MOST);
        void *a0 = pick_object(s, 0);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)n2;
        uint8_t *a3 = elements_most(s, n2, 4, MOST);
        void **a4 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 4) { free((void *)a4); a4 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        if (s->null_out == 4 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a4) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a4, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a4) adopt(s, ok ? *a4 : NULL, 127);
        free((void *)a3);
        free((void *)a4);
        break;
    }
    case 695: { /* IDXGIOutput6::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[695]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 152);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 152)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 152);
        free((void *)a0);
        break;
    }
    case 696: { /* IDXGIOutput6::CheckHardwareCompositionSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[696]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 697: { /* IDXGIOutputDuplication::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[697]++;
        typedef void (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 36);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        (void)f(this, a0);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (ok && s->keep_mode) note_out(s, 0, a0, 36);
        free((void *)a0);
        break;
    }
    case 698: { /* IDXGIOutputDuplication::AcquireNextFrame */
        void *this = pick_this(s, right);
        if (this == right) s->reached[698]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, void **);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 48);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 48)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 48);
        if (a2) adopt(s, ok ? *a2 : NULL, 128);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 699: { /* IDXGIOutputDuplication::GetFrameDirtyRects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[699]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = out_bytes(s, n0);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 700: { /* IDXGIOutputDuplication::GetFrameMoveRects */
        void *this = pick_this(s, right);
        if (this == right) s->reached[700]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = out_bytes(s, n0);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 701: { /* IDXGIOutputDuplication::GetFramePointerShape */
        void *this = pick_this(s, right);
        if (this == right) s->reached[701]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n0 = pick_count_most(s, MOST);
        uint32_t a0 = (uint32_t)n0;
        uint8_t *a1 = out_bytes(s, n0);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        uint8_t *a3 = out_bytes_fixed(s, 24);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(this, a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 3 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, 24)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (ok && s->keep_mode) note_out(s, 3, a3, 24);
        free((void *)a1);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    case 702: { /* IDXGIOutputDuplication::MapDesktopSurface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[702]++;
        uint8_t *w0 = out_bytes_fixed(s, 16);
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < 16; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 703: { /* IDXGIOutputDuplication::UnMapDesktopSurface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[703]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 704: { /* IDXGIOutputDuplication::ReleaseFrame */
        void *this = pick_this(s, right);
        if (this == right) s->reached[704]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 705: { /* IDXGIResource::GetSharedHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[705]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 706: { /* IDXGIResource::GetUsage */
        void *this = pick_this(s, right);
        if (this == right) s->reached[706]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 707: { /* IDXGIResource::SetEvictionPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[707]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 708: { /* IDXGIResource::GetEvictionPriority */
        void *this = pick_this(s, right);
        if (this == right) s->reached[708]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 709: { /* IDXGIResource1::CreateSubresourceSurface */
        void *this = pick_this(s, right);
        if (this == right) s->reached[709]++;
        typedef int32_t (*F)(void *, uint32_t, void **);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, 132);
        free((void *)a1);
        break;
    }
    case 710: { /* IDXGIResource1::CreateSharedHandle */
        void *this = pick_this(s, right);
        if (this == right) s->reached[710]++;
        uint8_t *w3 = out_bytes_fixed(s, 8);
        typedef int32_t (*F)(void *, uint8_t *, uint32_t, const uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint8_t *)pick_object(s, 1), (uint32_t)pick_value(s), (const uint8_t *)pick_object(s, 1), w3) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w3) { for (uint64_t i = 0; i < 8; i++) if (w3[i]) { s->counted[REFUSED_WRONG]++; break; } free(w3); }
        s->counted[REFUSED]++;
        break;
    }
    case 711: { /* IDXGISurface::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[711]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 20);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 20);
        free((void *)a0);
        break;
    }
    case 712: { /* IDXGISurface::Map */
        void *this = pick_this(s, right);
        if (this == right) s->reached[712]++;
        uint8_t *w0 = out_bytes_fixed(s, 16);
        typedef int32_t (*F)(void *, uint8_t *, uint32_t);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, w0, (uint32_t)pick_value(s)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        if (w0) { for (uint64_t i = 0; i < 16; i++) if (w0[i]) { s->counted[REFUSED_WRONG]++; break; } free(w0); }
        s->counted[REFUSED]++;
        break;
    }
    case 713: { /* IDXGISurface::Unmap */
        void *this = pick_this(s, right);
        if (this == right) s->reached[713]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f(this);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 714: { /* IDXGISurface1::GetDC */
        void *this = pick_this(s, right);
        if (this == right) s->reached[714]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 8);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 8);
        free((void *)a1);
        break;
    }
    case 715: { /* IDXGISurface1::ReleaseDC */
        void *this = pick_this(s, right);
        if (this == right) s->reached[715]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 716: { /* IDXGISurface2::GetResource */
        void *this = pick_this(s, right);
        if (this == right) s->reached[716]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **, uint8_t *);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 717: { /* IDXGISwapChain::Present */
        void *this = pick_this(s, right);
        if (this == right) s->reached[717]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 718: { /* IDXGISwapChain::GetBuffer */
        void *this = pick_this(s, right);
        if (this == right) s->reached[718]++;
        typedef int32_t (*F)(void *, uint32_t, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[9]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 719: { /* IDXGISwapChain::SetFullscreenState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[719]++;
        typedef int32_t (*F)(void *, int32_t, void *);
        F f = (F)((*(void ***)right)[10]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        void *a1 = s->polite ? held_kind_polite(s, 120, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 120) : pick_object(s, 1);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 720: { /* IDXGISwapChain::GetFullscreenState */
        void *this = pick_this(s, right);
        if (this == right) s->reached[720]++;
        typedef int32_t (*F)(void *, uint8_t *, void **);
        F f = (F)((*(void ***)right)[11]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        if (a1) adopt(s, ok ? *a1 : NULL, 120);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 721: { /* IDXGISwapChain::GetDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[721]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[12]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 72);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 72)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 72);
        free((void *)a0);
        break;
    }
    case 722: { /* IDXGISwapChain::ResizeBuffers */
        void *this = pick_this(s, right);
        if (this == right) s->reached[722]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint32_t, int32_t, uint32_t);
        F f = (F)((*(void ***)right)[13]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        uint32_t a2 = (uint32_t)pick_value(s);
        int32_t a3 = (int32_t)pick_value(s);
        uint32_t a4 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1, a2, a3, a4);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 723: { /* IDXGISwapChain::ResizeTarget */
        void *this = pick_this(s, right);
        if (this == right) s->reached[723]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[14]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 28);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 724: { /* IDXGISwapChain::GetContainingOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[724]++;
        typedef int32_t (*F)(void *, void **);
        F f = (F)((*(void ***)right)[15]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a0) adopt(s, ok ? *a0 : NULL, 120);
        free((void *)a0);
        break;
    }
    case 725: { /* IDXGISwapChain::GetFrameStatistics */
        void *this = pick_this(s, right);
        if (this == right) s->reached[725]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[16]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 32);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 32)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 32);
        free((void *)a0);
        break;
    }
    case 726: { /* IDXGISwapChain::GetLastPresentCount */
        void *this = pick_this(s, right);
        if (this == right) s->reached[726]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[17]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 727: { /* IDXGISwapChain1::GetDesc1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[727]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[18]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 48);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 48)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 48);
        free((void *)a0);
        break;
    }
    case 728: { /* IDXGISwapChain1::GetFullscreenDesc */
        void *this = pick_this(s, right);
        if (this == right) s->reached[728]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[19]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 20);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 20)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 20);
        free((void *)a0);
        break;
    }
    case 729: { /* IDXGISwapChain1::GetHwnd */
        void *this = pick_this(s, right);
        if (this == right) s->reached[729]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[20]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 8);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 8)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 8);
        free((void *)a0);
        break;
    }
    case 730: { /* IDXGISwapChain1::GetCoreWindow */
        void *this = pick_this(s, right);
        if (this == right) s->reached[730]++;
        typedef int32_t (*F)(void *, const uint8_t *, void **);
        F f = (F)((*(void ***)right)[21]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 731: { /* IDXGISwapChain1::Present1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[731]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint8_t *);
        F f = (F)((*(void ***)right)[22]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 732: { /* IDXGISwapChain1::IsTemporaryMonoSupported */
        void *this = pick_this(s, right);
        if (this == right) s->reached[732]++;
        typedef int32_t (*F)(void *);
        F f = (F)((*(void ***)right)[23]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 733: { /* IDXGISwapChain1::GetRestrictToOutput */
        void *this = pick_this(s, right);
        if (this == right) s->reached[733]++;
        typedef int32_t (*F)(void *, void **);
        F f = (F)((*(void ***)right)[24]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void **a0 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a0) adopt(s, ok ? *a0 : NULL, 120);
        free((void *)a0);
        break;
    }
    case 734: { /* IDXGISwapChain1::SetBackgroundColor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[734]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[25]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 16);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 735: { /* IDXGISwapChain1::GetBackgroundColor */
        void *this = pick_this(s, right);
        if (this == right) s->reached[735]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[26]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 16);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 16)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 16);
        free((void *)a0);
        break;
    }
    case 736: { /* IDXGISwapChain1::SetRotation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[736]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[27]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 737: { /* IDXGISwapChain1::GetRotation */
        void *this = pick_this(s, right);
        if (this == right) s->reached[737]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[28]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 738: { /* IDXGISwapChain2::SetSourceSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[738]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t);
        F f = (F)((*(void ***)right)[29]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint32_t a1 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 739: { /* IDXGISwapChain2::GetSourceSize */
        void *this = pick_this(s, right);
        if (this == right) s->reached[739]++;
        typedef int32_t (*F)(void *, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[30]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 740: { /* IDXGISwapChain2::SetMaximumFrameLatency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[740]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[31]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 741: { /* IDXGISwapChain2::GetMaximumFrameLatency */
        void *this = pick_this(s, right);
        if (this == right) s->reached[741]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[32]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 4);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 4);
        free((void *)a0);
        break;
    }
    case 742: { /* IDXGISwapChain2::GetFrameLatencyWaitableObject */
        void *this = pick_this(s, right);
        if (this == right) s->reached[742]++;
        typedef uintptr_t (*F)(void *);
        F f = (F)((*(void ***)right)[33]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 743: { /* IDXGISwapChain2::SetMatrixTransform */
        void *this = pick_this(s, right);
        if (this == right) s->reached[743]++;
        typedef int32_t (*F)(void *, const uint8_t *);
        F f = (F)((*(void ***)right)[34]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = maybe_bytes(s, 24);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a0);
        break;
    }
    case 744: { /* IDXGISwapChain2::GetMatrixTransform */
        void *this = pick_this(s, right);
        if (this == right) s->reached[744]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[35]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 24);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 24)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 24);
        free((void *)a0);
        break;
    }
    case 745: { /* IDXGISwapChain3::GetCurrentBackBufferIndex */
        void *this = pick_this(s, right);
        if (this == right) s->reached[745]++;
        typedef uint32_t (*F)(void *);
        F f = (F)((*(void ***)right)[36]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 746: { /* IDXGISwapChain3::CheckColorSpaceSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[746]++;
        typedef int32_t (*F)(void *, int32_t, uint8_t *);
        F f = (F)((*(void ***)right)[37]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(this, a0, a1);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        free((void *)a1);
        break;
    }
    case 747: { /* IDXGISwapChain3::SetColorSpace1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[747]++;
        typedef int32_t (*F)(void *, int32_t);
        F f = (F)((*(void ***)right)[38]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t a0 = (int32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 748: { /* IDXGISwapChain3::ResizeBuffers1 */
        void *this = pick_this(s, right);
        if (this == right) s->reached[748]++;
        typedef int32_t (*F)(void *, uint32_t, uint32_t, uint32_t, int32_t, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[39]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        if (f(this, (uint32_t)pick_value(s), (uint32_t)pick_value(s), (uint32_t)pick_value(s), (int32_t)pick_value(s), (uint32_t)pick_value(s), (uint8_t *)pick_object(s, 1), (uint8_t *)pick_object(s, 1)) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;
        s->counted[REFUSED]++;
        break;
    }
    case 749: { /* IDXGISwapChain4::SetHDRMetaData */
        void *this = pick_this(s, right);
        if (this == right) s->reached[749]++;
        typedef int32_t (*F)(void *, int32_t, uint32_t, const uint8_t *);
        F f = (F)((*(void ***)right)[40]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n1 = pick_count_most(s, MOST_BYTES);
        int32_t a0 = (int32_t)pick_value(s);
        uint32_t a1 = (uint32_t)n1;
        uint8_t *a2 = elements_most(s, n1, 1, MOST_BYTES);
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        free((void *)a2);
        break;
    }
    case 750: { /* IDXGISwapChainMedia::GetFrameStatisticsMedia */
        void *this = pick_this(s, right);
        if (this == right) s->reached[750]++;
        typedef int32_t (*F)(void *, uint8_t *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint8_t *a0 = out_bytes_fixed(s, 40);
        if (s->null_out == 0) { free((void *)a0); a0 = NULL; }
        int32_t st = f(this, a0);
        int ok = st >= 0;
        if (s->null_out == 0 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a0) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a0, 40)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 0, a0, 40);
        free((void *)a0);
        break;
    }
    case 751: { /* IDXGISwapChainMedia::SetPresentDuration */
        void *this = pick_this(s, right);
        if (this == right) s->reached[751]++;
        typedef int32_t (*F)(void *, uint32_t);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int32_t st = f(this, a0);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 752: { /* IDXGISwapChainMedia::CheckPresentDurationSupport */
        void *this = pick_this(s, right);
        if (this == right) s->reached[752]++;
        typedef int32_t (*F)(void *, uint32_t, uint8_t *, uint8_t *);
        F f = (F)((*(void ***)right)[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        uint8_t *a1 = out_bytes_fixed(s, 4);
        uint8_t *a2 = out_bytes_fixed(s, 4);
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(this, a0, a1, a2);
        int ok = st >= 0;
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 1, a1, 4);
        if (ok && s->keep_mode) note_out(s, 2, a2, 4);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 753: { /* IDXGraphicsAnalysis::BeginCapture */
        void *this = pick_this(s, right);
        if (this == right) s->reached[753]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 754: { /* IDXGraphicsAnalysis::EndCapture */
        void *this = pick_this(s, right);
        if (this == right) s->reached[754]++;
        typedef void (*F)(void *);
        F f = (F)((*(void ***)right)[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        (void)f(this);
        int ok = 1;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case SELF_HONEST:
    case SELF_SKIPS:
    case SELF_FAILS:
    case SELF_ZEROES:
    case SELF_ODD:
    case SELF_ALONE:
    case SELF_LATE: {
        (void)right;
        uint32_t first = 0x11111111u;
        uint32_t *out0 = s->null_out == 0 ? NULL : &first;
        int asks = which == SELF_SKIPS ? out0 != NULL : which == SELF_ODD ? out0 == NULL : 1;
        if (asks) SELF_ASKED++;
        if (out0) *out0 = 7;
        uint32_t second = which == SELF_ZEROES && !out0 ? 0 : which == SELF_LATE ? 5 : 9;
        s->last_ok = !(which == SELF_FAILS && !out0);
        if (s->keep_mode && s->last_ok) {
            if (out0) note_out(s, 0, (const uint8_t *)out0, 4);
            if (which != SELF_ALONE && !(which == SELF_LATE && out0)) note_out(s, 1, (const uint8_t *)&second, 4);
        }
        break;
    }
    default: break;
    }
}

static void call_export(State *s, const uintptr_t *exports, uint64_t which) {
    if (which < EXPORTS) s->reached[CASES + which]++;
    switch (which) {
    case 0: { /* CreateDXGIFactory */
        typedef int32_t (*F)(const uint8_t *, void **);
        F f = (F)(exports[0]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 1: { /* CreateDXGIFactory1 */
        typedef int32_t (*F)(const uint8_t *, void **);
        F f = (F)(exports[1]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int a0_interface = -1;
        uint8_t *a0 = pick_riid(s, &a0_interface);
        void **a1 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 1) { free((void *)a1); a1 = NULL; }
        int32_t st = f(a0, a1);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 1 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a1) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a1, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a1) adopt(s, ok ? *a1 : NULL, a0_interface);
        free((void *)a0);
        free((void *)a1);
        break;
    }
    case 2: { /* CreateDXGIFactory2 */
        typedef int32_t (*F)(uint32_t, const uint8_t *, void **);
        F f = (F)(exports[2]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 3: { /* DXGIDeclareAdapterRemovalSupport */
        typedef int32_t (*F)(void);
        F f = (F)(exports[3]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f();
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 4: { /* DXGIDisableVBlankVirtualization */
        typedef int32_t (*F)(void);
        F f = (F)(exports[4]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        int32_t st = f();
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        break;
    }
    case 5: { /* DXGIGetDebugInterface1 */
        typedef int32_t (*F)(uint32_t, const uint8_t *, void **);
        F f = (F)(exports[5]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint32_t a0 = (uint32_t)pick_value(s);
        int a1_interface = -1;
        uint8_t *a1 = pick_riid(s, &a1_interface);
        void **a2 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 2) { free((void *)a2); a2 = NULL; }
        int32_t st = f(a0, a1, a2);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        if (s->null_out == 2 && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a2) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a2, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a2) adopt(s, ok ? *a2 : NULL, a1_interface);
        free((void *)a1);
        free((void *)a2);
        break;
    }
    case 6: { /* D3D11CreateDevice */
        typedef int32_t (*F)(void *, int32_t, uintptr_t, uint32_t, const uint8_t *, uint32_t, uint32_t, void **, uint8_t *, void **);
        F f = (F)(exports[6]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n5 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 93, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 93) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uintptr_t a2 = (uintptr_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint8_t *a4 = elements_most(s, n5, 4, MOST);
        uint32_t a5 = (uint32_t)n5;
        uint32_t a6 = (uint32_t)pick_value(s);
        void **a7 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a8 = out_bytes_fixed(s, 4);
        void **a9 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 7) { free((void *)a7); a7 = NULL; }
        if (s->null_out == 8) { free((void *)a8); a8 = NULL; }
        if (s->null_out == 9) { free((void *)a9); a9 = NULL; }
        int32_t st = f(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9);
        int ok = st >= 0;
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a7) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a7, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a8) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a8, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a9) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a9, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 8, a8, 4);
        if (a7) adopt(s, ok ? *a7 : NULL, 16);
        if (a9) adopt(s, ok ? *a9 : NULL, 23);
        free((void *)a4);
        free((void *)a7);
        free((void *)a8);
        free((void *)a9);
        break;
    }
    case 7: { /* D3D11CreateDeviceAndSwapChain */
        typedef int32_t (*F)(void *, int32_t, uintptr_t, uint32_t, const uint8_t *, uint32_t, uint32_t, const uint8_t *, void **, void **, uint8_t *, void **);
        F f = (F)(exports[7]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        uint64_t n5 = pick_count_most(s, MOST);
        void *a0 = s->polite ? held_kind_polite(s, 93, 1) : s->null_out >= 0 || s->keep_mode ? held_kind(s, 93) : pick_object(s, 1);
        int32_t a1 = (int32_t)pick_value(s);
        uintptr_t a2 = (uintptr_t)pick_value(s);
        uint32_t a3 = (uint32_t)pick_value(s);
        uint8_t *a4 = elements_most(s, n5, 4, MOST);
        uint32_t a5 = (uint32_t)n5;
        uint32_t a6 = (uint32_t)pick_value(s);
        uint8_t *a7 = s->zero_checked ? zeroed(s, 72) : maybe_bytes(s, 72);
        void **a8 = (void **)out_bytes_fixed(s, sizeof(void *));
        void **a9 = (void **)out_bytes_fixed(s, sizeof(void *));
        uint8_t *a10 = out_bytes_fixed(s, 4);
        void **a11 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 8) { free((void *)a8); a8 = NULL; }
        if (s->null_out == 9) { free((void *)a9); a9 = NULL; }
        if (s->null_out == 10) { free((void *)a10); a10 = NULL; }
        if (s->null_out == 11) { free((void *)a11); a11 = NULL; }
        int32_t st = f(a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11);
        int ok = st >= 0;
        if (s->zero_checked) { s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a8) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a8, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a9) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a9, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a10) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a10, 4)) s->counted[FAILED_OUT_WRONG]++; }
        if (!ok && a11) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a11, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (ok && s->keep_mode) note_out(s, 10, a10, 4);
        if (a8) adopt(s, ok ? *a8 : NULL, 133);
        if (a9) adopt(s, ok ? *a9 : NULL, 16);
        if (a11) adopt(s, ok ? *a11 : NULL, 23);
        free((void *)a4);
        free((void *)a7);
        free((void *)a8);
        free((void *)a9);
        free((void *)a10);
        free((void *)a11);
        break;
    }
    case 8: { /* D3D12CreateDevice */
        typedef int32_t (*F)(void *, int32_t, const uint8_t *, void **);
        F f = (F)(exports[8]);
        if (!f) { fprintf(stderr, "C CALLER: a null entry\n"); abort(); }
        void *a0 = pick_object(s, 0);
        int32_t a1 = (int32_t)pick_value(s);
        int a2_interface = -1;
        uint8_t *a2 = pick_riid(s, &a2_interface);
        void **a3 = (void **)out_bytes_fixed(s, sizeof(void *));
        if (s->null_out == 3) { free((void *)a3); a3 = NULL; }
        int32_t st = f(a0, a1, a2, a3);
        int ok = st >= 0;
        if (s->null_riid) { s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }
        s->counted[ok ? SUCCEEDED : FAILED]++;
        s->last_ok = ok;
        if (!ok && a3) { s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a3, sizeof(void *))) s->counted[FAILED_OUT_WRONG]++; }
        if (a3) adopt(s, ok ? *a3 : NULL, a2_interface);
        free((void *)a2);
        free((void *)a3);
        break;
    }
    default: (void)exports; break;
    }
}


/* Sweeps at the start of each run: each asks every held kind for every interface it is not yet held as, calls each export
   and each case that takes an interface id once for every interface not yet held, then calls every case twice on an
   object held as its interface or one derived from it. A sweep's calls make objects the next one uses; sweeps go on
   until two in a row hold no new interface. */
#define SWEEPS 12

static int interfaces_held(State *s) {
    int held = 0;
    for (int at = 0; at < INTERFACES; at++) held += s->count[at] != 0;
    return held;
}

static void query_every_interface(State *s) {
    for (int have = 0; have < INTERFACES; have++) {
        if (!s->count[have]) continue;
        void *object = s->held[have][0];
        for (int want = 0; want < INTERFACES; want++) {
            if (s->count[want] || is_a(have, want)) continue;
            void *out = NULL;
            int32_t status = ((Querying)(*(void ***)object)[0])(object, IIDS[want], &out);
            s->counted[QUERY_INTERFACES]++;
            if (status >= 0) adopt(s, out, want);
            else if (out != NULL) s->counted[QUERY_LEFT_POINTER]++;
        }
    }
}

/* The comparing sweep's first call: the case (or, with `exports`, the export) called with every out given and its fixed
   outs kept, the random numbers put back after it, so that the call with one out null that follows makes the same choices.
   The out to be passed null is restored too; the call after it compares (keep_mode 2) only when this one asked the
   implementation as the case asks it (`wants`). */
static void keep_outs(State *s, uint64_t which, void *right, const uintptr_t *exports, uint64_t wants) {
    uint64_t rng = s->rng;
    int null_out = s->null_out;
    s->null_out = -1;
    s->keep_mode = 1;
    s->kept_valid = 0;
    uint64_t asked_before = s->asked();
    if (exports) call_export(s, exports, which);
    else call_slot(s, which, right);
    /* (A call that failed wrote nothing the case's code keeps: its outs are kept only when it succeeds.) */
    int kept = s->asked() - asked_before == wants;
    s->rng = rng;
    s->null_out = null_out;
    s->keep_mode = kept ? 2 : 0;
    s->compared_now = 0;
    s->dropped_now = 0;
}

/* After the call with out `position` null: noted in `bits` when it compared some other fixed out and each was as the call
   with every out given wrote it, in `dropped` when one was not. (A pair whose first call did not ask the implementation as
   the case asks it compares nothing: `keep_outs` left the comparing off; a call that failed notes no out.) */
static void compared_with_kept(State *s, uint64_t *bits, uint64_t *dropped, int position) {
    s->keep_mode = 0;
    if (s->compared_now && !s->dropped_now) *bits |= 1ull << position;
    if (s->dropped_now) *dropped |= 1ull << position;
}

/* One out-pointer of a case (or, with `exports`, of an export) passed null: the call tried until it succeeds having asked
   the implementation exactly as the case asks it (`wants`: the null out-pointer drops only the answer, never the call), up
   to NULL_TRIES times, its other arguments drawn anew each time, every other try politely (so that its objects and
   descriptions are sometimes ones it takes), a case asking an interface by id (`riid`) asking each id in turn. Such a call
   is noted in `answered` (bit `position`); which out-pointers must be is the Rust side's (`NULL_ANSWERED`). In the comparing
   sweep each try is a pair (`keep_outs`, `compared_with_kept`), every try made, noted in `compared` or `dropped` instead. */
static void try_null_out(State *s, uint64_t which, void *right, const uintptr_t *exports, int position, int riid, uint64_t wants,
                         uint64_t *answered, uint64_t *compared, uint64_t *dropped) {
    s->null_out = position;
    for (int again = 0; again < NULL_TRIES; again++) {
        if (riid) s->forced_riid = again % INTERFACES;
        s->polite = again % 2;
        if (s->compare_outs) keep_outs(s, which, right, exports, wants);
        uint64_t asked_before = s->asked();
        if (exports) call_export(s, exports, which);
        else call_slot(s, which, right);
        uint64_t asked = s->asked() - asked_before;
        s->polite = 0;
        s->counted[NULL_OUTS]++;
        /* The comparing sweep tries every pair: one that differs on any try is seen. */
        if (s->compare_outs) {
            compared_with_kept(s, compared, dropped, position);
            continue;
        }
        if (s->last_ok && asked == wants) { *answered |= 1ull << position; break; }
    }
    s->forced_riid = -1;
    s->null_out = -1;
}

/* Each answer the serving glue gives itself of an object it made: the object made, politely, by the method that makes it, then
   the answer asked, until one is not zero (a description the glue numbers, of the first word the row names and small words,
   is drawn within a few tries), up to NULL_TRIES times. Each answered is counted MADE_ANSWERED. */
static void ask_answers_of_made(State *s) {
    for (int row = 0; row < MADE_ANSWERS; row++) {
        const uint16_t maker = MADE_ANSWER[row][0], answerer = MADE_ANSWER[row][1], interface = MADE_ANSWER[row][2];
        void *device = NULL;
        for (uint64_t at = 0; at < INTERFACES && !device; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[maker])) device = s->held[at][0];
        uint64_t before = s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED];
        for (int again = 0; device && again < NULL_TRIES && s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED] == before; again++) {
            if (s->count[interface] == POOL) release(s, s->held[interface][--s->count[interface]]);
            uint32_t held = s->count[interface];
            s->forced_riid = interface;
            s->first_word = MADE_ANSWER[row][3];
            s->polite = 1;
            call_slot(s, maker, device);
            s->polite = 0;
            s->first_word = -1;
            s->forced_riid = -1;
            if (s->count[interface] > held) call_slot(s, answerer, s->held[interface][held]);
        }
        if (s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED] != before) s->counted[MADE_ANSWERED]++;
    }
}

static void sweep(State *s, const uintptr_t *exports) {
    s->exact = 1;
    int quiet = 0;
    for (int pass = 0; pass < SWEEPS && quiet < 2; pass++) {
        int before = interfaces_held(s);
        query_every_interface(s);
        for (uint64_t which = 0; which < EXPORTS; which++) {
            /* An export that takes no interface id (D3D11CreateDevice) is called a few times a pass, so that the objects
               it makes are held by the sweeps however many other cases the set has. */
            if (!EXPORT_RIID[which]) {
                for (int again = 0; again < 8; again++) call_export(s, exports, which);
                s->counted[SWEPT]++;
                continue;
            }
            for (int want = 0; want < INTERFACES; want++) {
                if (s->count[want]) continue;
                s->forced_riid = want;
                call_export(s, exports, which);
                s->forced_riid = -1;
                s->counted[SWEPT]++;
            }
        }
        for (uint64_t which = 0; which < CASES; which++) {
            void *right = NULL;
            uint64_t start = below(s, INTERFACES);
            for (uint64_t step = 0; step < INTERFACES && !right; step++) {
                uint64_t at = (start + step) % INTERFACES;
                if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][below(s, s->count[at])];
            }
            if (!right) continue;
            if (CASE_RIID[which]) {
                for (int want = 0; want < INTERFACES; want++) {
                    if (s->count[want]) continue;
                    s->forced_riid = want;
                    call_slot(s, which, right);
                    s->forced_riid = -1;
                    s->counted[SWEPT]++;
                }
            }
            /* A case that makes objects from a description is tried until it hands one out, up to 48 times. */
            int tries = CASE_MAKES[which] ? 48 : 2;
            for (int again = 0; again < tries; again++) {
                uint64_t adopted = s->counted[ADOPTED];
                call_slot(s, which, right);
                s->counted[SWEPT]++;
                if (CASE_MAKES[which] && again >= 1 && s->counted[ADOPTED] > adopted) break;
            }
        }
        quiet = interfaces_held(s) == before ? quiet + 1 : 0;
    }
    ask_answers_of_made(s);
    /* Each case once with each of its out-pointers null: a required one is answered E_POINTER before anything else
       (counted NULL_OUT_ACCEPTED otherwise), and no reference is handed through a null one (the run's end sees every
       object the implementation made released). */
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_OUTS[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        for (int position = 0; position < 32; position++) {
            if (!(CASE_OUTS[which] >> position & 1)) continue;
            try_null_out(s, which, right, NULL, position, CASE_RIID[which], CASE_ASKS[which], &s->answered[which], &s->compared[which], &s->dropped[which]);
        }
    }
    /* The exports too, each out-pointer null in turn, every other try politely, until a call succeeds having asked the
       implementation once (up to NULL_TRIES tries). */
    for (uint64_t which = 0; which < EXPORTS; which++) {
        for (int position = 0; position < 32; position++) {
            if (!(EXPORT_OUTS[which] >> position & 1)) continue;
            try_null_out(s, which, NULL, exports, position, EXPORT_RIID[which], 1, &s->answered[CASES + which], &s->compared[CASES + which], &s->dropped[CASES + which]);
        }
    }
    /* Each case and export taking a description the header's ranges judge, called politely with that description
       zeroed: refused E_INVALIDARG before the implementation is asked (counted CHECKED_ACCEPTED otherwise). */
    s->zero_checked = 1;
    s->polite = 1;
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_CHECKED[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        for (int again = 0; again < 8; again++) call_slot(s, which, right);
        s->answered[which] |= 1ull << CHECKED_BIT;
    }
    for (uint64_t which = 0; which < EXPORTS; which++) {
        if (!EXPORT_CHECKED[which]) continue;
        for (int again = 0; again < 8; again++) call_export(s, exports, which);
        s->answered[CASES + which] |= 1ull << CHECKED_BIT;
    }
    s->polite = 0;
    s->zero_checked = 0;
    /* Each case and export taking an interface id, called politely with the id null: refused E_INVALIDARG before the
       implementation is asked (counted NULL_RIID_ACCEPTED otherwise), every out given left zeros (FAILED_OUT_WRONG
       otherwise). */
    s->null_riid = 1;
    s->polite = 1;
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_RIID[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        s->riid_seen = 0;
        for (int again = 0; again < 8 && !s->riid_seen; again++) {
            uint64_t asked_before = s->asked();
            call_slot(s, which, right);
            if (s->asked() != asked_before) s->counted[NULL_RIID_ACCEPTED]++;
        }
        if (s->riid_seen) s->answered[which] |= 1ull << NULL_RIID_BIT;
    }
    for (uint64_t which = 0; which < EXPORTS; which++) {
        if (!EXPORT_RIID[which]) continue;
        s->riid_seen = 0;
        for (int again = 0; again < 8 && !s->riid_seen; again++) {
            uint64_t asked_before = s->asked();
            call_export(s, exports, which);
            if (s->asked() != asked_before) s->counted[NULL_RIID_ACCEPTED]++;
        }
        if (s->riid_seen) s->answered[CASES + which] |= 1ull << NULL_RIID_BIT;
    }
    s->polite = 0;
    s->null_riid = 0;
    s->exact = 0;
}

/* `calls` calls picked at random: mostly an entry of an object held, now and then an export, a release, a query or an
   added reference. */
static void random_calls(State *s, const uintptr_t *exports, uint64_t calls) {
    for (uint64_t at = 0; at < calls; at++) {
        s->counted[CALLS]++;
        uint64_t roll = below(s, 256);
        if (roll == 0 && EXPORTS) { call_export(s, exports, below(s, EXPORTS)); s->counted[EXPORTS_CALLED]++; }
        else if (roll < 6) release_one(s);
        else if (roll < 14) query_one(s);
        else if (roll < 16) add_ref_one(s);
        else {
            int interface = -1;
            void *right = held_as(s, &interface);
            if (!right) s->counted[SKIPPED]++;
            else if (CASE_COUNT[interface]) call_slot(s, CASES_OF[interface][below(s, CASE_COUNT[interface])], right);
            else s->counted[SKIPPED]++;
        }
    }
}

typedef struct Job { uint64_t seed, calls; const uintptr_t *exports; State *state; uint64_t (*asked)(void); } Job;

static void *run_thread(void *argument) {
    Job *job = argument;
    State *s = job->state;
    s->rng = job->seed;
    s->asked = job->asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    /* The exports first, until some object is held. */
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, job->exports, below(s, EXPORTS ? EXPORTS : 1));
        s->counted[EXPORTS_CALLED]++;
        if (any_held(s) && tries > 64) break;
    }
    sweep(s, job->exports);
    random_calls(s, job->exports, job->calls);
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    return NULL;
}

/* The self-test of the sweeps' judgment, over the stand-in entries (SELF_CASES). `results` gets whether the null sweep
   noted out-pointer 0 answered for the honest entry, the skipping one and the failing one; then, for the honest, the
   zeroing, the odd, the lone and the late entry in turn, whether the comparing sweep noted it compared and dropped. */
int hostile_c_self_test(uint64_t *results) {
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->asked = self_asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    s->exact = 1;
    static const uint64_t SWEPT[3] = {SELF_HONEST, SELF_SKIPS, SELF_FAILS};
    static const uint64_t COMPARED_ONES[5] = {SELF_HONEST, SELF_ZEROES, SELF_ODD, SELF_ALONE, SELF_LATE};
    uint64_t unused = 0;
    for (int at = 0; at < 3; at++) {
        uint64_t answered = 0;
        try_null_out(s, SWEPT[at], NULL, NULL, 0, 0, 1, &answered, &unused, &unused);
        results[at] = answered & 1;
    }
    s->compare_outs = 1;
    for (int at = 0; at < 5; at++) {
        uint64_t compared = 0, dropped = 0;
        try_null_out(s, COMPARED_ONES[at], NULL, NULL, 0, 0, 1, &unused, &compared, &dropped);
        results[3 + 2 * at] = compared & 1;
        results[4 + 2 * at] = dropped & 1;
    }
    free(s);
    return 0;
}

/* The comparing sweep, on one thread: the exports until some object is held, `calls` calls at random to hold objects of
   more kinds, then the sweeps, each null out-pointer's call paired with a call with every out given (`keep_outs`); writes
   what it counted and, per case then per export, the out-pointers whose null call wrote every other fixed out as the given
   call did, and those whose did not. */
int hostile_c_compare(uint64_t seed, uint64_t calls, const uintptr_t *exports, size_t count, uint64_t *report, uint64_t *compared, uint64_t *dropped, size_t compared_count, uint64_t (*asked)(void)) {
    if (count != EXPORTS || compared_count != CASES + EXPORTS || !asked) return 1;
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->rng = seed * 0x9e3779b97f4a7c15ull + 1;
    s->asked = asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    s->compare_outs = 1;
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, exports, below(s, EXPORTS ? EXPORTS : 1));
        if (any_held(s) && tries > 64) break;
    }
    random_calls(s, exports, calls);
    sweep(s, exports);
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    for (int counted = 0; counted < COUNTED; counted++) report[counted] = s->counted[counted];
    for (size_t which = 0; which < compared_count; which++) {
        compared[which] = s->compared[which];
        dropped[which] = s->dropped[which];
    }
    free(s);
    return 0;
}

/* The limit sweep, on one thread: the exports until some object is held, `calls` calls at random and the sweeps to hold an
   object of every kind the caller can, then each limit of `entries` (a case or export, the pick's number in its call, the
   limit: three words each) judged on its own. The call is made politely on its own object with that pick at the limit,
   every other count 0 or 1, until it reaches the implementation (up to LIMIT_TRIES tries, each with other choices); then
   the same call again, every choice the same (the random numbers put back), with that pick one past the limit. Writes
   three words per entry: the tries the first call took (LIMIT_TRIES when none reached the implementation), the calls of
   the implementation the call at the limit made, and those the call one past it made. */

int hostile_c_limits(uint64_t seed, uint64_t calls, const uintptr_t *exports, size_t count, const uint64_t *entries, size_t entry_count, uint64_t *results, uint64_t (*asked)(void)) {
    if (count != EXPORTS || !asked) return 1;
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->rng = seed * 0x9e3779b97f4a7c15ull + 1;
    s->asked = asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, exports, below(s, EXPORTS ? EXPORTS : 1));
        if (any_held(s) && tries > 64) break;
    }
    random_calls(s, exports, calls);
    sweep(s, exports);
    for (size_t at = 0; at < entry_count; at++) {
        uint64_t which = entries[3 * at], pick = entries[3 * at + 1], most = entries[3 * at + 2];
        results[3 * at] = LIMIT_TRIES;
        results[3 * at + 1] = 0;
        results[3 * at + 2] = 0;
        if (which >= CASES + EXPORTS) continue;
        s->exact = 1;
        s->polite = 1;
        s->limit_on = 1;
        s->limit_pick = (int)pick;
        for (uint64_t again = 0; again < LIMIT_TRIES; again++) {
            void *right = NULL;
            if (which < CASES) {
                uint64_t start = below(s, INTERFACES);
                for (uint64_t step = 0; step < INTERFACES && !right; step++) {
                    uint64_t of = (start + step) % INTERFACES;
                    if (s->count[of] && is_a((int)of, CASE_INTERFACE[which])) right = s->held[of][below(s, s->count[of])];
                }
                if (!right) break;
            }
            /* One buffer's start for every address of the call, and one heap's for every descriptor (a live one's or not: the
               next try chooses again). */
            s->limit_address = s->addresses_count ? s->addresses[below(s, s->addresses_count)] : 0;
            s->limit_descriptor = s->starts_count ? s->starts[below(s, s->starts_count)] : 0;
            uint64_t rng = s->rng;
            s->picks = 0;
            s->limit_count = most;
            uint64_t before = s->asked();
            if (which < CASES) call_slot(s, which, right);
            else call_export(s, exports, which - CASES);
            uint64_t reached = s->asked() - before;
            if (!reached) continue;
            s->rng = rng;
            s->picks = 0;
            s->limit_count = most + 1;
            before = s->asked();
            if (which < CASES) call_slot(s, which, right);
            else call_export(s, exports, which - CASES);
            results[3 * at] = again;
            results[3 * at + 1] = reached;
            results[3 * at + 2] = s->asked() - before;
            break;
        }
        s->limit_on = 0;
        s->polite = 0;
        s->exact = 0;
    }
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    free(s);
    return 0;
}

int hostile_c_run(uint64_t seed, uint64_t calls, uint32_t threads, const uintptr_t *exports, size_t count, uint64_t *report, uint64_t *reached, uint64_t *answered, size_t reached_count, uint64_t (*asked)(void)) {
    if (count != EXPORTS || reached_count != CASES + EXPORTS || threads == 0 || threads > 64 || !asked) return 1;
    pthread_t ids[64];
    Job jobs[64];
    State *states = calloc(threads, sizeof(State));
    if (!states) return 2;
    for (uint32_t at = 0; at < threads; at++) {
        jobs[at] = (Job){seed * 0x9e3779b97f4a7c15ull + at + 1, calls, exports, &states[at], asked};
        if (pthread_create(&ids[at], NULL, run_thread, &jobs[at]) != 0) { free(states); return 3; }
    }
    for (uint32_t at = 0; at < threads; at++) pthread_join(ids[at], NULL);
    for (int counted = 0; counted < COUNTED; counted++) {
        report[counted] = 0;
        for (uint32_t at = 0; at < threads; at++) report[counted] += states[at].counted[counted];
    }
    for (size_t which = 0; which < reached_count; which++) {
        reached[which] = 0;
        answered[which] = 0;
        for (uint32_t at = 0; at < threads; at++) {
            reached[which] += states[at].reached[which];
            answered[which] |= states[at].answered[which];
        }
    }
    free(states);
    return 0;
}

//! The names `convert` refuses by (`ConvertError::Unsupported`), each defined once.

/// A program using two of the views dxil-spirv declares of one buffer at one binding (one for each
/// element type it finds the buffer accessed in), which WGSL cannot declare.
pub const ALIASED_VIEW: &str = "AliasedView";
pub const ATOMIC_SIGNEDNESS: &str = "AtomicSignedness";
pub const ATOMIC_TYPE: &str = "AtomicType";
pub const BINDINGS_BEYOND_LIMIT: &str = "BindingsBeyondLimit";
pub const BLEND_IN_SHADER_MULTISAMPLED: &str = "BlendInShaderMultisampled";
pub const BUILT_IN: &str = "BuiltIn";
pub const BUILT_IN_ARRAY: &str = "BuiltInArray";
pub const CALCULATE_LEVEL_OF_DETAIL: &str = "CalculateLevelOfDetail";
pub const CALCULATE_LEVEL_OF_DETAIL_CUBE: &str = "CalculateLevelOfDetailCube";
/// A centroid position in a pixel program run per sample into several samples: Direct3D gives the
/// centroid of the whole pixel's coverage, of which a program run per sample sees its own sample only.
pub const CENTROID_POSITION_PER_SAMPLE: &str = "CentroidPositionPerSample";
pub const CLEAR_DIMENSION: &str = "ClearDimension";
pub const CLIP_DISTANCE: &str = "ClipDistance";
pub const CLIP_DISTANCE_PER_SAMPLE: &str = "ClipDistancePerSample";
pub const CLIP_DISTANCE_SAMPLES: &str = "ClipDistanceSamples";
/// A component past its vector in dxbc-spirv's IR: its loads through a dynamically indexed range of
/// registers whose component mask has a gap address the components as though it had none.
pub const COMPONENT_PAST_VECTOR: &str = "ComponentPastVector";
pub const CONSTANTS_AS_TEXTURE_LAYOUT: &str = "ConstantsAsTextureLayout";
pub const CONSTANT_COMPONENT_INDEXING: &str = "ConstantComponentIndexing";
pub const CONTINUE_CONSTRUCT: &str = "ContinueConstruct";
pub const COUNTER_USE: &str = "CounterUse";
pub const CULL_DISTANCE: &str = "CullDistance";
pub const DECODED_FORMAT: &str = "DecodedFormat";
pub const DECODED_TEXTURE: &str = "DecodedTexture";
pub const DEPTH_GATHER_COMPONENT: &str = "DepthGatherComponent";
pub const DEPTH_SAMPLE_BIAS: &str = "DepthSampleBias";
pub const DEPTH_SAMPLE_GRADIENT: &str = "DepthSampleGradient";
pub const DEPTH_SAMPLE_LEVEL: &str = "DepthSampleLevel";
pub const DOMAIN_INPUT: &str = "DomainInput";
pub const DOMAIN_INPUT_LOCATION: &str = "DomainInputLocation";
pub const DOMAIN_INPUT_SHAPE: &str = "DomainInputShape";
pub const DOMAIN_POINT_COUNT: &str = "DomainPointCount";
pub const DOMAIN_WITHOUT_CONTROL_POINTS: &str = "DomainWithoutControlPoints";
pub const DUAL_SOURCE_WITHOUT_TWO_TARGETS: &str = "DualSourceWithoutTwoTargets";
pub const DYNAMIC_OFFSET: &str = "DynamicOffset";
pub const EARLY_TESTS_PER_SAMPLE: &str = "EarlyTestsPerSample";
pub const EARLY_TESTS_SAMPLES: &str = "EarlyTestsSamples";
pub const EVALUATED_CENTROID_INPUT: &str = "EvaluatedCentroidInput";
pub const FILTER_IN_SHADER_DIMENSION: &str = "FilterInShaderDimension";
pub const FILTER_IN_SHADER_ON_CUBE: &str = "FilterInShaderOnCube";
pub const FILTER_IN_SHADER_ON_DEPTH: &str = "FilterInShaderOnDepth";
pub const FILTER_IN_SHADER_ON_INTEGER: &str = "FilterInShaderOnInteger";
pub const FLOAT_64: &str = "Float64";
pub const FLOAT_CLEAR_OF_INTEGER: &str = "FloatClearOfInteger";
pub const FLOAT_TO_INT_WIDTH: &str = "FloatToIntWidth";
pub const GEOMETRY_INPUT: &str = "GeometryInput";
pub const GEOMETRY_INPUT_SHAPE: &str = "GeometryInputShape";
pub const GEOMETRY_OUTPUT: &str = "GeometryOutput";
/// A DXIL geometry shader taking patches: dxil-spirv converts no such input primitive.
/// A geometry shader writing cull distances, in the replay form (WebGL 2): the replay's slots keep
/// one vertex of a primitive, not all of them, so no slot can tell whether its primitive is dropped.
pub const GEOMETRY_CULL_DISTANCE_REPLAY: &str = "GeometryCullDistanceReplay";
pub const GEOMETRY_STREAMS: &str = "GeometryStreams";
pub const GEOMETRY_VARIANT: &str = "GeometryVariant";
/// A view declared `globallycoherent`: neither WebGPU nor WebGL 2 makes stores seen across
/// workgroups before the dispatch ends.
pub const GLOBALLY_COHERENT: &str = "GloballyCoherent";
pub const HULL_INPUT: &str = "HullInput";
pub const HULL_INPUT_SHAPE: &str = "HullInputShape";
pub const HULL_OUTPUT: &str = "HullOutput";
pub const HULL_OUTPUT_LOCATION: &str = "HullOutputLocation";
pub const INNER_COVERAGE: &str = "InnerCoverage";
pub const INPUT_ARRAY: &str = "InputArray";
pub const INPUT_TARGET: &str = "InputTarget";
pub const INTERPOLATE_AT: &str = "InterpolateAt";
pub const INT_16_BITCAST: &str = "Int16Bitcast";
pub const INT_16_STAGE_VALUE: &str = "Int16StageValue";
pub const INT_16_STORAGE: &str = "Int16Storage";
/// Line coverage for a program whose target 0 is not four floats, which has no alpha to multiply.
pub const LINE_COVERAGE_TARGET: &str = "LineCoverageTarget";
pub const LINKED_CLIP_DISTANCE_COUNT: &str = "LinkedClipDistanceCount";
pub const LINKED_LOCATION_TAKEN: &str = "LinkedLocationTaken";
pub const LOD_BIAS_ON_COMPARISON: &str = "LodBiasOnComparison";
pub const LOD_BIAS_ON_DEPTH_LEVEL: &str = "LodBiasOnDepthLevel";
pub const LOOP_LATCH: &str = "LoopLatch";
pub const MIN_LOD_ON_COMPARISON: &str = "MinLodOnComparison";
pub const MIRROR_ONCE_ON_DEPTH: &str = "MirrorOnceOnDepth";
pub const MULTISAMPLED_ARRAY_TEXTURE: &str = "MultisampledArrayTexture";
pub const MULTISAMPLED_STORAGE: &str = "MultisampledStorage";
pub const MUL_EXTENDED: &str = "MulExtended";
pub const NESTED_ARRAY_CONSTANT: &str = "NestedArrayConstant";
pub const NESTING_BEYOND_LIMIT: &str = "NestingBeyondLimit";
pub const NON_FINITE_CONSTANT: &str = "NonFiniteConstant";
pub const NON_FINITE_CONSTANT_ARRAY: &str = "NonFiniteConstantArray";
pub const NORM_AS_INTEGER: &str = "NormAsInteger";
pub const OUTPUT_ARRAY: &str = "OutputArray";
pub const PACKED_VERTEX_INPUT: &str = "PackedVertexInput";
pub const PRIMITIVE_ID: &str = "PrimitiveId";
/// A pixel program's primitive index inside a struct of inputs, which the primitive route does not
/// replace.
pub const PRIMITIVE_ID_IN_STRUCT: &str = "PrimitiveIdInStruct";
pub const PROVOKING_REWRITE: &str = "ProvokingRewrite";
pub const PULLED_INPUT_IN_STRUCT: &str = "PulledInputInStruct";
pub const PULLED_INPUT_TYPE: &str = "PulledInputType";
pub const PULLED_INPUT_WIDTH: &str = "PulledInputWidth";
pub const PUSH_DATA: &str = "PushData";
pub const RASTERIZER_ORDERED_VIEW: &str = "RasterizerOrderedView";
pub const READ_WRITE_STORAGE_FORMAT: &str = "ReadWriteStorageFormat";
pub const REGISTER_SPACE: &str = "RegisterSpace";
pub const RENDER_TARGET_ARRAY_INDEX: &str = "RenderTargetArrayIndex";
pub const RESOURCE_ARRAY: &str = "ResourceArray";
/// A sample whose texture and sampler are picked from arrays at indices not known to be one.
pub const RESOURCE_ARRAY_PAIR: &str = "ResourceArrayPair";
pub const ROOT_SIGNATURE_LAYOUT: &str = "RootSignatureLayout";
pub const SAMPLED_THROUGH_ARGUMENT: &str = "SampledThroughArgument";
/// A texture sampled or gathered through a view of another kind than the program declares.
pub const SAMPLED_VIEW_KIND: &str = "SampledViewKind";
pub const SAMPLER_ARGUMENT: &str = "SamplerArgument";
pub const SAMPLE_CLAMP: &str = "SampleClamp";
pub const SAMPLE_COMPARE_BIAS: &str = "SampleCompareBias";
pub const SAMPLE_COMPARE_GRADIENT: &str = "SampleCompareGradient";
pub const SAMPLE_COMPARE_LEVEL: &str = "SampleCompareLevel";
pub const SAMPLE_COUNT: &str = "SampleCount";
pub const SAMPLE_POSITION: &str = "SamplePosition";
pub const SNORM_MOST_NEGATIVE: &str = "SnormMostNegative";
pub const SPARSE_FEEDBACK: &str = "SparseFeedback";
pub const SPIR_V: &str = "SpirV";
pub const STAGE: &str = "Stage";
pub const STAGE_VALUE_TYPE: &str = "StageValueType";
pub const STENCIL_REF: &str = "StencilRef";
pub const STORAGE_FORMAT: &str = "StorageFormat";
pub const STORAGE_FORMAT_ABSENT: &str = "StorageFormatAbsent";
pub const STORAGE_IMAGE_ATOMICS: &str = "StorageImageAtomics";
pub const STORAGE_OFFSET_OF_BLOCK: &str = "StorageOffsetOfBlock";
pub const STORAGE_PACKED: &str = "StoragePacked";
pub const STREAM_OUTPUT: &str = "StreamOutput";
pub const STRUCT_ATOMIC: &str = "StructAtomic";
pub const STRUCT_CONSTANT: &str = "StructConstant";
pub const SUBGROUPS_IN_VERTEX: &str = "SubgroupsInVertex";
pub const SUBGROUP_BARRIER: &str = "SubgroupBarrier";
pub const SWITCH_FALLTHROUGH: &str = "SwitchFallthrough";
pub const SWITCH_WITHOUT_MERGE: &str = "SwitchWithoutMerge";
/// A view's component mapping on a texture slot the program reads as neither sampled nor depth.
pub const SWIZZLED_DEPTH: &str = "SwizzledDepth";
pub const TARGETS_IN_SHADER: &str = "TargetsInShader";
pub const TEXELS_THROUGH_BUFFER_IN_GEOMETRY: &str = "TexelsThroughBufferInGeometry";
pub const TEXELS_THROUGH_BUFFER_USE: &str = "TexelsThroughBufferUse";
pub const TEXEL_POINTER_USE: &str = "TexelPointerUse";
pub const TEXTURE_1D_ATOMIC: &str = "Texture1DAtomic";
pub const TEXTURE_ARGUMENT: &str = "TextureArgument";
pub const TEXTURE_INFO_OF_STORAGE: &str = "TextureInfoOfStorage";
pub const TYPED_BUFFER: &str = "TypedBuffer";
pub const TYPED_BUFFER_ATOMIC_FORMAT: &str = "TypedBufferAtomicFormat";
pub const TYPED_BUFFER_FORMAT: &str = "TypedBufferFormat";
pub const TYPED_BUFFER_FORMAT_ABSENT: &str = "TypedBufferFormatAbsent";
pub const TYPED_BUFFER_STORAGE_AS_TEXTURE: &str = "TypedBufferStorageAsTexture";
pub const TYPED_BUFFER_USE: &str = "TypedBufferUse";
pub const TYPE_16_BIT: &str = "Type16Bit";
pub const TYPE_64_BIT_INTEGER: &str = "Type64BitInteger";
/// A type of LLVM that DXIL does not have (dxc writes a `ppc_fp128` constant for some programs).
pub const TYPE_OUTSIDE_DXIL: &str = "TypeOutsideDxil";
/// An array declared without a length where `VariantKey::register_ranges` holds no range sizing it.
pub const UNBOUNDED_RESOURCE_ARRAY: &str = "UnboundedResourceArray";
pub const VECTOR_LOAD_ACROSS_ELEMENTS: &str = "VectorLoadAcrossElements";
pub const VECTOR_STORE_ACROSS_ELEMENTS: &str = "VectorStoreAcrossElements";
pub const VIEWPORT_ARRAY_INDEX: &str = "ViewportArrayIndex";

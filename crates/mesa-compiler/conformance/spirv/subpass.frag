#version 450
// A fragment program reading two input attachments, one multisampled, for the flat form's subpass dimension (only
// SPIR-V brings them): glslangValidator -V --target-env vulkan1.1 subpass.frag -o subpass.spv
layout(input_attachment_index = 0, set = 0, binding = 0) uniform subpassInput given;
layout(input_attachment_index = 1, set = 0, binding = 1) uniform subpassInputMS samples;
layout(location = 0) out vec4 colour;
void main() {
    colour = subpassLoad(given) + subpassLoad(samples, 1);
}

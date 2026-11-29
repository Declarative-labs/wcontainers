/* What the operation tests (operations_run.rs) flatten: each operation flat.c gives a number of its own, one a program,
 * built in NIR directly (no front end's optimizer folds it away), and the variables only a program a front end never
 * writes holds. Built only with the `standalone` feature, beside the routes the tests link. */
#include "bridge_private.h"

#include <string.h>

#include "compiler/glsl_types.h"
#include "nir.h"
#include "nir_builder.h"
#include "util/format/u_formats.h"
#include "util/ralloc.h"

/* What a program gave the operation looked for, when no instruction of its name was flattened. */
#define WC_NOT_FLATTENED UINT32_MAX

/* Every operation of WC_ALU_OPS, in its order; then one flat.c gives another's number, and one it does not take. */
#define WC_NIR_OP(name) nir_op_##name,
static const nir_op alu_ops[] = {WC_ALU_OPS(WC_NIR_OP) nir_op_fcanonicalize, nir_op_fsat};
#undef WC_NIR_OP

/* Every intrinsic intrinsic_of names, in its order (the three of registers made by the flattening itself), then one it
 * does not take. */
static const nir_intrinsic_op intrinsics[] = {
   nir_intrinsic_load_deref,
   nir_intrinsic_store_deref,
   nir_intrinsic_decl_reg,
   nir_intrinsic_load_reg,
   nir_intrinsic_store_reg,
   nir_intrinsic_vulkan_resource_index,
   nir_intrinsic_load_vulkan_descriptor,
   nir_intrinsic_load_vertex_id,
   nir_intrinsic_load_instance_id,
   nir_intrinsic_load_front_face,
   nir_intrinsic_load_frag_coord,
   nir_intrinsic_load_sample_id,
   nir_intrinsic_load_local_invocation_id,
   nir_intrinsic_load_global_invocation_id,
   nir_intrinsic_load_workgroup_id,
   nir_intrinsic_load_num_workgroups,
   nir_intrinsic_load_local_invocation_index,
   nir_intrinsic_demote,
   nir_intrinsic_terminate,
   nir_intrinsic_demote_if,
   nir_intrinsic_terminate_if,
   nir_intrinsic_barrier,
   nir_intrinsic_deref_buffer_array_length,
   nir_intrinsic_ddx,
   nir_intrinsic_ddy,
   nir_intrinsic_ddx_fine,
   nir_intrinsic_ddy_fine,
   nir_intrinsic_ddx_coarse,
   nir_intrinsic_ddy_coarse,
   nir_intrinsic_load_point_coord,
   nir_intrinsic_image_deref_load,
   nir_intrinsic_image_deref_store,
   nir_intrinsic_image_deref_size,
   nir_intrinsic_deref_atomic,
   nir_intrinsic_deref_atomic_swap,
   nir_intrinsic_demote_samples,
   nir_intrinsic_load_sample_mask_in,
   nir_intrinsic_load_primitive_id,
   nir_intrinsic_load_invocation_id,
   nir_intrinsic_emit_vertex,
   nir_intrinsic_emit_vertex_with_counter,
   nir_intrinsic_end_primitive,
   nir_intrinsic_end_primitive_with_counter,
   nir_intrinsic_load_tess_coord,
   nir_intrinsic_load_patch_vertices_in,
   nir_intrinsic_image_deref_atomic,
   nir_intrinsic_image_deref_atomic_swap,
   nir_intrinsic_load_helper_invocation,
   nir_intrinsic_load_ubo,
};

/* The number of operations wc_operations_flattened writes: the ALU operations, the intrinsics, and the three variables'
 * mode, dimension and format. */
#define WC_OPERATIONS (ARRAY_SIZE(alu_ops) + ARRAY_SIZE(intrinsics) + 3)

/* A value of `components` components of an operand type (its size, or 32 bits; a boolean of 1 bit unsized). */
static nir_def *
operand(nir_builder *b, nir_alu_type type, unsigned components)
{
   const unsigned size = nir_alu_type_get_type_size(type);
   nir_def *scalar;
   switch (nir_alu_type_get_base_type(type)) {
   case nir_type_bool:
      scalar = size > 1 ? nir_imm_intN_t(b, 0, size) : nir_imm_true(b);
      break;
   case nir_type_float:
      scalar = nir_imm_floatN_t(b, 0.5, size ? size : 32);
      break;
   default:
      scalar = nir_imm_intN_t(b, 1, size ? size : 32);
      break;
   }
   return nir_replicate(b, scalar, components);
}

/* A compute program of nothing yet. */
static nir_builder
program(void)
{
   return nir_builder_init_simple_shader(MESA_SHADER_COMPUTE, wc_compiler_options(), "operation");
}

/* The program flattened, and the number given its first instruction named `name` (WC_NOT_FLATTENED when there is
 * none or the flattening failed); the program is freed. */
static uint32_t
flattened_op(nir_shader *nir, const char *name)
{
   struct wc_flat flat;
   uint32_t op = WC_NOT_FLATTENED;
   if (wc_nir_flatten(nir, 0, &flat)) {
      for (uint32_t i = 0; i < flat.instr_count; i++) {
         if (flat.instrs[i].name && strcmp(flat.instrs[i].name, name) == 0) {
            op = flat.instrs[i].op;
            break;
         }
      }
      wc_flat_free(&flat);
   }
   ralloc_free(nir);
   return op;
}

/* The number flat.c gives an ALU operation, from a program of that one operation on constants. */
static uint32_t
alu_number(nir_op op)
{
   nir_builder b = program();
   const nir_op_info *info = &nir_op_infos[op];
   nir_def *srcs[NIR_ALU_MAX_INPUTS];
   for (unsigned s = 0; s < info->num_inputs; s++)
      srcs[s] = operand(&b, info->input_types[s], info->input_sizes[s] ? info->input_sizes[s] : 1);
   nir_build_alu_src_arr(&b, op, srcs);
   return flattened_op(b.shader, info->name);
}

/* A variable of `mode` and `type` in the program, and a deref of it. */
static nir_deref_instr *
deref_of(nir_builder *b, nir_variable_mode mode, const struct glsl_type *type)
{
   nir_variable *var = nir_variable_create(b->shader, mode, type, "operand");
   return nir_build_deref_var(b, var);
}

/* The number flat.c gives an intrinsic, from a program of that one intrinsic: a deref first source of a storage block's
 * word or array of words, or of an image, as the intrinsic takes; every other source a constant of its components. */
static uint32_t
intrinsic_number(nir_intrinsic_op op)
{
   nir_builder b = program();
   const nir_intrinsic_info *info = &nir_intrinsic_infos[op];
   if (op == nir_intrinsic_decl_reg || op == nir_intrinsic_load_reg || op == nir_intrinsic_store_reg) {
      /* Made by the flattening of a value each branch of an if writes and code after it reads (a phi). */
      nir_if *branch = nir_push_if(&b, nir_imm_true(&b));
      nir_def *then_value = nir_fadd(&b, nir_imm_float(&b, 0.5), nir_imm_float(&b, 0.25));
      nir_push_else(&b, branch);
      nir_def *else_value = nir_fmul(&b, nir_imm_float(&b, 0.5), nir_imm_float(&b, 0.25));
      nir_pop_if(&b, branch);
      nir_fneg(&b, nir_if_phi(&b, then_value, else_value));
      return flattened_op(b.shader, info->name);
   }
   nir_intrinsic_instr *intr = nir_intrinsic_instr_create(b.shader, op);
   intr->num_components = 1;
   nir_deref_instr *deref = NULL;
   switch (op) {
   case nir_intrinsic_load_deref:
   case nir_intrinsic_store_deref:
   case nir_intrinsic_deref_atomic:
   case nir_intrinsic_deref_atomic_swap:
      deref = deref_of(&b, nir_var_mem_ssbo, glsl_uint_type());
      break;
   case nir_intrinsic_deref_buffer_array_length:
      deref = deref_of(&b, nir_var_mem_ssbo, glsl_array_type(glsl_uint_type(), 0, 4));
      break;
   case nir_intrinsic_image_deref_load:
   case nir_intrinsic_image_deref_store:
   case nir_intrinsic_image_deref_size:
   case nir_intrinsic_image_deref_atomic:
   case nir_intrinsic_image_deref_atomic_swap:
      deref = deref_of(&b, nir_var_image, glsl_image_type(GLSL_SAMPLER_DIM_2D, false, GLSL_TYPE_UINT));
      nir_intrinsic_set_image_dim(intr, GLSL_SAMPLER_DIM_2D);
      break;
   default:
      break;
   }
   for (unsigned s = 0; s < info->num_srcs; s++) {
      if (s == 0 && deref) {
         intr->src[s] = nir_src_for_ssa(&deref->def);
         continue;
      }
      unsigned components = info->src_components[s];
      if (components == 0 || components > NIR_MAX_VEC_COMPONENTS)
         components = 1;
      const bool condition = op == nir_intrinsic_demote_if || op == nir_intrinsic_terminate_if;
      intr->src[s] = nir_src_for_ssa(condition ? nir_imm_true(&b) : nir_replicate(&b, nir_imm_int(&b, 1), components));
   }
   if (nir_intrinsic_has_write_mask(intr))
      nir_intrinsic_set_write_mask(intr, 1);
   /* The image's own type (an unsigned 32-bit word), which NIR's validator holds the operation to. */
   if (nir_intrinsic_has_dest_type(intr))
      nir_intrinsic_set_dest_type(intr, nir_type_uint32);
   if (nir_intrinsic_has_src_type(intr))
      nir_intrinsic_set_src_type(intr, nir_type_uint32);
   if (info->has_dest) {
      unsigned components = info->dest_components ? info->dest_components : 1;
      nir_def_init(&intr->instr, &intr->def, components, op == nir_intrinsic_load_front_face || op == nir_intrinsic_load_helper_invocation ? 1 : 32);
   }
   nir_builder_instr_insert(&b, &intr->instr);
   return flattened_op(b.shader, info->name);
}

/* What flat.c gives three variables no front end writes: one of a mode the flat form has no kind for (global memory),
 * a texture of a dimension it has none for (external), an image of a format it has none for (R64_UINT). Each is
 * written to `out` (mode, dimension, format), or WC_NOT_FLATTENED. */
static void
others(uint32_t *out)
{
   nir_builder b = program();
   nir_variable_create(b.shader, nir_var_mem_global, glsl_uint_type(), "global");
   nir_variable_create(b.shader, nir_var_uniform, glsl_texture_type(GLSL_SAMPLER_DIM_EXTERNAL, false, GLSL_TYPE_FLOAT), "external");
   nir_variable *image = nir_variable_create(b.shader, nir_var_image, glsl_image_type(GLSL_SAMPLER_DIM_2D, false, GLSL_TYPE_UINT64), "wide");
   image->data.image.format = PIPE_FORMAT_R64_UINT;
   out[0] = out[1] = out[2] = WC_NOT_FLATTENED;
   struct wc_flat flat;
   if (wc_nir_flatten(b.shader, 0, &flat)) {
      for (uint32_t v = 0; v < flat.var_count; v++) {
         const struct wc_flat_var *var = &flat.vars[v];
         const struct wc_flat_type *type = &flat.types[var->type];
         if (type->kind == WC_TYPE_SCALAR)
            out[0] = var->mode;
         else if (type->kind == WC_TYPE_TEXTURE)
            out[1] = type->dim;
         else if (type->kind == WC_TYPE_IMAGE)
            out[2] = var->format;
      }
      wc_flat_free(&flat);
   }
   ralloc_free(b.shader);
}

/* Writes to `out` (room for `room` numbers) the number flat.c gives each ALU operation of `alu_ops`, then each
 * intrinsic of `intrinsics`, then `others`' three; returns how many it wrote (0 when `room` is too small). */
uint32_t
wc_operations_flattened(uint32_t *out, uint32_t room)
{
   if (room < WC_OPERATIONS)
      return 0;
   /* Mesa's type tables, held while the programs are built (wc_init's reference). */
   wc_init();
   uint32_t at = 0;
   for (size_t k = 0; k < ARRAY_SIZE(alu_ops); k++)
      out[at++] = alu_number(alu_ops[k]);
   for (size_t k = 0; k < ARRAY_SIZE(intrinsics); k++)
      out[at++] = intrinsic_number(intrinsics[k]);
   others(&out[at]);
   wc_finish();
   return at + 3;
}

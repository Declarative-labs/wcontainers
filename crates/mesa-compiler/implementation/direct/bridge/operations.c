/* What the operation tests (operations_run.rs) flatten: each operation flat.c gives a number of its own, one a program,
 * built in NIR directly (no front end's optimizer folds it away), and the variables only a program a front end never
 * writes holds. Built only with the `standalone` feature, beside the routes the tests link. */
#include "bridge_private.h"

#include <string.h>

#include "compiler/glsl_types.h"
#include "nir.h"
#include "nir_builder.h"
#include "nir_xfb_info.h"
#include "util/format/u_formats.h"
#include "util/ralloc.h"
#include "spirv-tools/libspirv.h"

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
   }
   wc_flat_free(&flat);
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
   }
   wc_flat_free(&flat);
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

/* ----- The flat form's fields, each from a program built for it (flat_facts_run in operations_run.rs states each value
 * by flat.h's meaning). ----- */

/* The program flattened into `flat`, or false; the program is freed either way, `flat` by the caller (wc_flat_free,
 * whatever the result). */
static bool
flattened(nir_shader *nir, struct wc_flat *flat)
{
   const bool made = wc_nir_flatten(nir, 0, flat);
   ralloc_free(nir);
   return made;
}

/* The first instruction of `kind` (and of `op`, unless WC_NOT_FLATTENED), or NULL. */
static const struct wc_flat_instr *
first_of(const struct wc_flat *flat, enum wc_flat_kind kind, uint32_t op)
{
   for (uint32_t i = 0; i < flat->instr_count; i++) {
      if (flat->instrs[i].kind == kind && (op == WC_NOT_FLATTENED || flat->instrs[i].op == op))
         return &flat->instrs[i];
   }
   return NULL;
}

/* The first instruction named `name`, or NULL. */
static const struct wc_flat_instr *
named(const struct wc_flat *flat, const char *name)
{
   for (uint32_t i = 0; i < flat->instr_count; i++) {
      if (flat->instrs[i].name && strcmp(flat->instrs[i].name, name) == 0)
         return &flat->instrs[i];
   }
   return NULL;
}

/* The facts written so far, and room for them. */
struct facts {
   uint32_t *out;
   uint32_t at;
   uint32_t room;
};

static void
fact(struct facts *facts, uint32_t value)
{
   if (facts->at < facts->room)
      facts->out[facts->at] = value;
   facts->at++;
}

/* A field of an instruction found, or WC_NOT_FLATTENED for none. */
#define FIELD_OF(instr, field) ((instr) ? (uint32_t)(instr)->field : WC_NOT_FLATTENED)

/* A variable of `mode` and `type` added to the program. */
static nir_variable *
variable(nir_builder *b, nir_variable_mode mode, const struct glsl_type *type)
{
   return nir_variable_create(b->shader, mode, type, "fact");
}

/* The types and variables: an atomic counter (a type of no kind the flat form has); a float with an initialiser and
 * without; a matrix; matrices laid out row-major and column-major; a multisampled arrayed, a 3D and a cube texture;
 * a bare sampler; a block of a word and a vec4 at byte 16. */
static void
type_facts(struct facts *facts)
{
   nir_builder b = program();
   variable(&b, nir_var_uniform, glsl_atomic_uint_type());
   nir_variable *initialised = variable(&b, nir_var_uniform, glsl_float_type());
   nir_constant *value = rzalloc(b.shader, nir_constant);
   value->values[0].f32 = 7.5f;
   initialised->constant_initializer = value;
   variable(&b, nir_var_uniform, glsl_matrix_type(GLSL_TYPE_FLOAT, 4, 4));
   variable(&b, nir_var_mem_ssbo, glsl_explicit_matrix_type(glsl_matrix_type(GLSL_TYPE_FLOAT, 2, 2), 8, true));
   variable(&b, nir_var_mem_ssbo, glsl_explicit_matrix_type(glsl_matrix_type(GLSL_TYPE_FLOAT, 2, 2), 8, false));
   variable(&b, nir_var_uniform, glsl_texture_type(GLSL_SAMPLER_DIM_MS, true, GLSL_TYPE_FLOAT));
   variable(&b, nir_var_uniform, glsl_texture_type(GLSL_SAMPLER_DIM_3D, false, GLSL_TYPE_FLOAT));
   variable(&b, nir_var_uniform, glsl_texture_type(GLSL_SAMPLER_DIM_CUBE, false, GLSL_TYPE_FLOAT));
   variable(&b, nir_var_uniform, glsl_bare_sampler_type());
   glsl_struct_field fields[2];
   memset(fields, 0, sizeof(fields));
   fields[0].type = glsl_uint_type();
   fields[0].name = "word";
   fields[0].offset = 0;
   fields[1].type = glsl_vec4_type();
   fields[1].name = "after";
   fields[1].offset = 16;
   variable(&b, nir_var_mem_ssbo, glsl_struct_type(fields, 2, "block", false));
   struct wc_flat flat;
   const bool made = flattened(b.shader, &flat) && flat.var_count == 10;
   const struct wc_flat_type *t[10];
   for (uint32_t v = 0; v < 10; v++)
      t[v] = made ? &flat.types[flat.vars[v].type] : NULL;
   fact(facts, FIELD_OF(t[0], kind));
   fact(facts, FIELD_OF(t[1], dim));
   fact(facts, FIELD_OF(t[1], sampled));
   fact(facts, made ? flat.vars[0].initialised : WC_NOT_FLATTENED);
   fact(facts, made ? flat.vars[1].initialised : WC_NOT_FLATTENED);
   fact(facts, made && flat.initialiser_count == 1 ? flat.initialisers[0] : WC_NOT_FLATTENED);
   fact(facts, FIELD_OF(t[2], kind));
   fact(facts, made ? flat.types[t[2]->element].kind : WC_NOT_FLATTENED);
   fact(facts, FIELD_OF(t[2], row_major));
   fact(facts, FIELD_OF(t[3], row_major));
   fact(facts, FIELD_OF(t[3], stride));
   fact(facts, FIELD_OF(t[4], row_major));
   fact(facts, FIELD_OF(t[5], dim));
   fact(facts, FIELD_OF(t[5], arrayed));
   fact(facts, FIELD_OF(t[5], multisampled));
   fact(facts, FIELD_OF(t[6], dim));
   fact(facts, FIELD_OF(t[7], dim));
   fact(facts, FIELD_OF(t[8], kind));
   fact(facts, FIELD_OF(t[8], sampled));
   fact(facts, made ? (uint32_t)flat.fields[t[9]->element + 1].offset : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
}

/* A fragment program of one texture instruction of `op` on a texture of `dim` and result `type` (`component` a
 * gather's), with an operand of `extra` besides the texture, the sampler and the coordinate (nir_num_tex_src_types for
 * none, or the operands an operation needs: txb's bias, txl's level, txd's derivatives); flattened into `flat`. */
static bool
textured(nir_texop op, enum glsl_sampler_dim dim, nir_alu_type type, unsigned component, nir_tex_src_type extra,
         struct wc_flat *flat)
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_FRAGMENT, wc_compiler_options(), "texture");
   const enum glsl_base_type base = nir_get_glsl_base_type_for_nir_type(type);
   nir_variable *texture = variable(&b, nir_var_uniform, glsl_texture_type(dim, false, base));
   nir_variable *sampler = variable(&b, nir_var_uniform, glsl_bare_sampler_type());
   const unsigned coords = dim == GLSL_SAMPLER_DIM_2D ? 2 : 3;
   nir_def *coord = nir_replicate(&b, nir_imm_float(&b, 0.5), coords);
   nir_tex_src srcs[5];
   unsigned count = 0;
   srcs[count++] = nir_tex_src_for_ssa(nir_tex_src_coord, coord);
   srcs[count++] = nir_tex_src_for_ssa(nir_tex_src_texture_deref, &nir_build_deref_var(&b, texture)->def);
   srcs[count++] = nir_tex_src_for_ssa(nir_tex_src_sampler_deref, &nir_build_deref_var(&b, sampler)->def);
   if (op == nir_texop_txd) {
      srcs[count++] = nir_tex_src_for_ssa(nir_tex_src_ddx, coord);
      srcs[count++] = nir_tex_src_for_ssa(nir_tex_src_ddy, coord);
   } else if (extra != nir_num_tex_src_types) {
      srcs[count++] = nir_tex_src_for_ssa(extra, nir_imm_float(&b, 0.25));
   }
   nir_tex_instr *tex = nir_tex_instr_create(b.shader, count);
   tex->op = op;
   tex->sampler_dim = dim;
   tex->dest_type = type;
   tex->coord_components = coords;
   tex->component = component;
   for (unsigned s = 0; s < count; s++)
      tex->src[s] = srcs[s];
   nir_def_init(&tex->instr, &tex->def, op == nir_texop_lod ? 2 : 4, 32);
   nir_builder_instr_insert(&b, &tex->instr);
   /* Its first component stored to a storage block: a result no step may drop. */
   nir_store_deref(&b, deref_of(&b, nir_var_mem_ssbo, glsl_uint_type()), nir_channel(&b, &tex->def, 0), 1);
   return flattened(b.shader, flat);
}

/* The texture instruction of a program `textured` made, or NULL. */
static const struct wc_flat_instr *
texture_of(const struct wc_flat *flat)
{
   const struct wc_flat_instr *found = first_of(flat, WC_FLAT_TEX, WC_NOT_FLATTENED);
   return found ? found : first_of(flat, WC_FLAT_UNSUPPORTED, WC_NOT_FLATTENED);
}

/* One fact of a texture instruction: its kind, op, component, result's scalar, dimension or bias operand. */
enum texture_fact { TEX_KIND, TEX_OP, TEX_COMPONENT, TEX_TYPE, TEX_DIM, TEX_NO_BIAS };

static void
texture_fact(struct facts *facts, nir_texop op, enum glsl_sampler_dim dim, nir_alu_type type, unsigned component,
             nir_tex_src_type extra, enum texture_fact which)
{
   struct wc_flat flat;
   const struct wc_flat_instr *i = textured(op, dim, type, component, extra, &flat) ? texture_of(&flat) : NULL;
   fact(facts, which == TEX_KIND        ? FIELD_OF(i, kind)
               : which == TEX_OP        ? FIELD_OF(i, op)
               : which == TEX_COMPONENT ? FIELD_OF(i, component)
               : which == TEX_TYPE      ? FIELD_OF(i, type)
               : which == TEX_DIM       ? FIELD_OF(i, dim)
                                        : FIELD_OF(i, tex[WC_TEX_SRC_BIAS]));
   wc_flat_free(&flat);
}

/* The texture instructions: each operation's number, a gather's component, the result's scalar of a float and an
 * integer texture, a 3D and a cube texture's dimension, an operation and an operand of no kind the flat form has, and
 * no bias operand where none was given. */
static void
tex_facts(struct facts *facts)
{
   const nir_tex_src_type none = nir_num_tex_src_types;
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, none, TEX_OP);
   texture_fact(facts, nir_texop_txb, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, nir_tex_src_bias, TEX_OP);
   texture_fact(facts, nir_texop_txl, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, nir_tex_src_lod, TEX_OP);
   texture_fact(facts, nir_texop_txd, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, none, TEX_OP);
   texture_fact(facts, nir_texop_tg4, GLSL_SAMPLER_DIM_2D, nir_type_float32, 2, none, TEX_OP);
   texture_fact(facts, nir_texop_tg4, GLSL_SAMPLER_DIM_2D, nir_type_float32, 2, none, TEX_COMPONENT);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, none, TEX_TYPE);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_2D, nir_type_int32, 0, none, TEX_TYPE);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_3D, nir_type_float32, 0, none, TEX_DIM);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_CUBE, nir_type_float32, 0, none, TEX_DIM);
   texture_fact(facts, nir_texop_lod, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, none, TEX_KIND);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, nir_tex_src_min_lod, TEX_KIND);
   texture_fact(facts, nir_texop_tex, GLSL_SAMPLER_DIM_2D, nir_type_float32, 0, none, TEX_NO_BIAS);
}

/* The intrinsics' values: a resource index's set and binding, a register's components and bits, a register array (not
 * taken), an atomic's operation, two barriers' workgroup execution, workgroup memory and buffer memory; an instruction
 * without a value has none and no source; the values counted one past the last. */
static void
intrinsic_facts(struct facts *facts)
{
   nir_builder b = program();
   nir_intrinsic_instr *index = nir_intrinsic_instr_create(b.shader, nir_intrinsic_vulkan_resource_index);
   index->num_components = 1;
   index->src[0] = nir_src_for_ssa(nir_imm_int(&b, 0));
   nir_intrinsic_set_desc_set(index, 3);
   nir_intrinsic_set_binding(index, 5);
   nir_def_init(&index->instr, &index->def, 1, 32);
   nir_builder_instr_insert(&b, &index->instr);
   nir_decl_reg(&b, 3, 32, 0);
   nir_decl_reg(&b, 2, 32, 4);
   nir_deref_instr *word = deref_of(&b, nir_var_mem_ssbo, glsl_uint_type());
   nir_deref_atomic(&b, 32, &word->def, nir_imm_int(&b, 1), .atomic_op = nir_atomic_op_imax);
   nir_barrier(&b, .execution_scope = SCOPE_WORKGROUP, .memory_scope = SCOPE_WORKGROUP,
               .memory_semantics = NIR_MEMORY_ACQ_REL, .memory_modes = nir_var_mem_shared);
   nir_barrier(&b, .execution_scope = SCOPE_NONE, .memory_scope = SCOPE_DEVICE,
               .memory_semantics = NIR_MEMORY_ACQ_REL, .memory_modes = nir_var_mem_ssbo);
   struct wc_flat flat;
   const bool made = flattened(b.shader, &flat);
   const struct wc_flat_instr *resource = made ? first_of(&flat, WC_FLAT_INTRINSIC, WC_INTRINSIC_VULKAN_RESOURCE_INDEX) : NULL;
   const struct wc_flat_instr *reg = NULL;
   const struct wc_flat_instr *atomic = made ? first_of(&flat, WC_FLAT_INTRINSIC, WC_INTRINSIC_DEREF_ATOMIC) : NULL;
   const struct wc_flat_instr *barriers[2] = {NULL, NULL};
   uint32_t last = 0;
   for (uint32_t i = 0; made && i < flat.instr_count; i++) {
      const struct wc_flat_instr *at = &flat.instrs[i];
      if (at->kind == WC_FLAT_INTRINSIC && at->op == WC_INTRINSIC_DECL_REG && at->components == 3 && !reg)
         reg = at;
      if (at->kind == WC_FLAT_INTRINSIC && at->op == WC_INTRINSIC_BARRIER)
         barriers[barriers[0] ? 1 : 0] = at;
      if (at->def != WC_NONE && at->def + 1 > last)
         last = at->def + 1;
   }
   /* The register array, the program's one instruction not taken. */
   const struct wc_flat_instr *array = made ? first_of(&flat, WC_FLAT_UNSUPPORTED, WC_NOT_FLATTENED) : NULL;
   fact(facts, FIELD_OF(resource, value[0]));
   fact(facts, FIELD_OF(resource, value[1]));
   fact(facts, FIELD_OF(reg, components));
   fact(facts, FIELD_OF(reg, bits));
   fact(facts, FIELD_OF(array, kind));
   fact(facts, FIELD_OF(atomic, value[WC_COMPONENTS - 1]));
   for (unsigned n = 0; n < 2; n++) {
      fact(facts, FIELD_OF(barriers[n], value[0]));
      fact(facts, FIELD_OF(barriers[n], value[1]));
      fact(facts, FIELD_OF(barriers[n], value[2]));
   }
   fact(facts, FIELD_OF(barriers[0], def));
   fact(facts, FIELD_OF(barriers[0], src[0].def));
   fact(facts, made ? flat.values - last : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
}

/* The kind of the first instruction of a program that is neither a constant nor a deref, or WC_NOT_FLATTENED. */
static uint32_t
first_kind(nir_shader *nir)
{
   struct wc_flat flat;
   const bool made = flattened(nir, &flat);
   uint32_t kind = WC_NOT_FLATTENED;
   for (uint32_t i = 0; made && i < flat.instr_count && kind == WC_NOT_FLATTENED; i++) {
      if (flat.instrs[i].kind != WC_FLAT_CONST && flat.instrs[i].kind != WC_FLAT_DEREF)
         kind = flat.instrs[i].kind;
   }
   wc_flat_free(&flat);
   return kind;
}

/* What the flat form does not take, each its first instruction's kind: a 16-bit addition, a 64-bit constant, a loop
 * with a continue construct. */
static void
refused_facts(struct facts *facts)
{
   nir_builder b = program();
   nir_iadd(&b, nir_imm_intN_t(&b, 1, 16), nir_imm_intN_t(&b, 2, 16));
   fact(facts, first_kind(b.shader));
   b = program();
   nir_imm_int64(&b, 5);
   struct wc_flat flat;
   const bool made = flattened(b.shader, &flat);
   fact(facts, made ? FIELD_OF(first_of(&flat, WC_FLAT_UNSUPPORTED, WC_NOT_FLATTENED), kind) : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
   b = program();
   nir_loop *loop = nir_push_loop(&b);
   nir_loop_add_continue_construct(loop);
   nir_jump(&b, nir_jump_break);
   nir_push_continue(&b, loop);
   nir_pop_loop(&b, loop);
   fact(facts, first_kind(b.shader));
}

/* The derefs: a struct's field, a cast's mode, and one of no kind the flat form has (a pointer as an array). */
static void
deref_facts(struct facts *facts)
{
   nir_builder b = program();
   glsl_struct_field fields[2];
   memset(fields, 0, sizeof(fields));
   fields[0].type = glsl_uint_type();
   fields[0].name = "first";
   fields[1].type = glsl_uint_type();
   fields[1].name = "second";
   fields[1].offset = 4;
   nir_variable *block = variable(&b, nir_var_mem_ssbo, glsl_struct_type(fields, 2, "block", false));
   nir_deref_instr *whole = nir_build_deref_var(&b, block);
   nir_load_deref(&b, nir_build_deref_struct(&b, whole, 1));
   nir_deref_instr *cast = nir_build_deref_cast(&b, &nir_build_deref_var(&b, block)->def, nir_var_mem_ssbo, glsl_uint_type(), 4);
   nir_load_deref(&b, cast);
   nir_load_deref(&b, nir_build_deref_ptr_as_array(&b, cast, nir_imm_int(&b, 1)));
   struct wc_flat flat;
   const bool made = flattened(b.shader, &flat);
   fact(facts, made ? FIELD_OF(first_of(&flat, WC_FLAT_DEREF, WC_DEREF_STRUCT), value[0]) : WC_NOT_FLATTENED);
   fact(facts, made ? FIELD_OF(first_of(&flat, WC_FLAT_DEREF, WC_DEREF_CAST), value[0]) : WC_NOT_FLATTENED);
   fact(facts, made ? FIELD_OF(named(&flat, "a deref of another kind"), kind) : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
}

/* A vertex program's lowered stage values: a float output, an integer output, an output indexed at run time (not
 * taken) and an input; each output's interpolation, the stores' and the load's numbers, a store's `arrayed`. */
static void
stage_facts(struct facts *facts)
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_VERTEX, wc_compiler_options(), "stage");
   b.shader->info.io_lowered = true;
   nir_def *at = nir_load_input(&b, 4, 32, nir_imm_int(&b, 0), .dest_type = nir_type_float32,
                                .io_semantics = {.location = VERT_ATTRIB_GENERIC0, .num_slots = 1});
   nir_store_output(&b, at, nir_imm_int(&b, 0), .write_mask = 0xf, .src_type = nir_type_float32,
                    .io_semantics = {.location = VARYING_SLOT_VAR0, .num_slots = 1});
   nir_store_output(&b, nir_f2i32(&b, at), nir_imm_int(&b, 0), .write_mask = 0xf, .src_type = nir_type_int32,
                    .io_semantics = {.location = VARYING_SLOT_VAR1, .num_slots = 1});
   nir_store_output(&b, at, nir_load_vertex_id(&b), .write_mask = 0xf, .src_type = nir_type_float32,
                    .io_semantics = {.location = VARYING_SLOT_VAR2, .num_slots = 2});
   struct wc_flat flat;
   const bool made = flattened(b.shader, &flat);
   uint32_t interpolation[2] = {WC_NOT_FLATTENED, WC_NOT_FLATTENED};
   for (uint32_t v = 0; made && v < flat.var_count; v++) {
      const struct wc_flat_var *var = &flat.vars[v];
      if (var->mode == WC_VAR_OUTPUT && var->builtin == WC_BUILTIN_NONE && var->location < 2)
         interpolation[var->location] = var->interpolation;
   }
   const struct wc_flat_instr *store = made ? first_of(&flat, WC_FLAT_INTRINSIC, WC_INTRINSIC_STORE_STAGE) : NULL;
   fact(facts, interpolation[0]);
   fact(facts, interpolation[1]);
   fact(facts, store ? WC_INTRINSIC_STORE_STAGE : WC_NOT_FLATTENED);
   fact(facts, FIELD_OF(store, sources));
   fact(facts, FIELD_OF(store, arrayed));
   fact(facts, made && first_of(&flat, WC_FLAT_INTRINSIC, WC_INTRINSIC_LOAD_STAGE) ? WC_INTRINSIC_LOAD_STAGE : WC_NOT_FLATTENED);
   fact(facts, made ? FIELD_OF(named(&flat, "a stage value indexed at run time"), kind) : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
}

/* A geometry program of primitives the flat form has no value for (quads in, lines out) emitting to stream 1, and an
 * evaluation program of no domain and no spacing. */
static void
declaration_facts(struct facts *facts)
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_GEOMETRY, wc_compiler_options(), "geometry");
   b.shader->info.gs.input_primitive = MESA_PRIM_QUADS;
   b.shader->info.gs.output_primitive = MESA_PRIM_LINES;
   b.shader->info.gs.vertices_out = 1;
   nir_emit_vertex(&b, .stream_id = 1);
   struct wc_flat flat;
   bool made = flattened(b.shader, &flat);
   fact(facts, made ? FIELD_OF(first_of(&flat, WC_FLAT_INTRINSIC, WC_INTRINSIC_EMIT_VERTEX), value[0]) : WC_NOT_FLATTENED);
   fact(facts, made ? flat.geometry.input : WC_NOT_FLATTENED);
   fact(facts, made ? flat.geometry.output : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
   b = nir_builder_init_simple_shader(MESA_SHADER_TESS_EVAL, wc_compiler_options(), "evaluation");
   b.shader->info.tess._primitive_mode = TESS_PRIMITIVE_UNSPECIFIED;
   b.shader->info.tess.spacing = TESS_SPACING_UNSPECIFIED;
   made = flattened(b.shader, &flat);
   fact(facts, made ? flat.tessellation.domain : WC_NOT_FLATTENED);
   fact(facts, made ? flat.tessellation.spacing : WC_NOT_FLATTENED);
   wc_flat_free(&flat);
}

/* ----- Programs as st/mesa hands them to the driver (st_glsl_to_nir.cpp's st_link_glsl_to_nir): their IO lowered and
 * the stage values' own variables removed, which no front end of the trait does. ----- */

static nir_builder
handed_over(void)
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_VERTEX, wc_compiler_options(), "handed over");
   b.shader->info.io_lowered = true;
   return b;
}

/* The vertex attribute `at`, a vec4. */
static nir_def *
attribute(nir_builder *b, unsigned at)
{
   return nir_load_input(b, 4, 32, nir_imm_int(b, 0), .base = at, .dest_type = nir_type_float32,
                         .io_semantics = {.location = VERT_ATTRIB_GENERIC0 + at, .num_slots = 1});
}

/* `value` written to the components of `slot` from `first` on. */
static void
written(nir_builder *b, nir_def *value, gl_varying_slot slot, unsigned first)
{
   nir_store_output(b, value, nir_imm_int(b, 0), .component = first, .write_mask = BITFIELD_MASK(value->num_components),
                    .src_type = nir_type_float32, .io_semantics = {.location = slot, .num_slots = 1});
}

/* A sum of two attributes marked exact, as GLSL's linker marks what an invariant output is made from. */
static nir_def *
exact_sum(nir_builder *b)
{
   b->fp_math_ctrl = nir_fp_exact;
   nir_def *sum = nir_fadd(b, attribute(b, 0), attribute(b, 1));
   b->fp_math_ctrl = nir_fp_fast_math;
   return sum;
}

/* Arithmetic the compiler may reorder. */
static nir_def *
plain_product(nir_builder *b)
{
   return nir_fmul(b, attribute(b, 0), attribute(b, 1));
}

/* Whether each generic output from location 0 to `outputs` is invariant in the flat form of the program. */
static void
invariant_facts(struct facts *facts, nir_builder *b, uint32_t outputs)
{
   struct wc_flat flat;
   const bool made = flattened(b->shader, &flat);
   for (uint32_t location = 0; location < outputs; location++) {
      uint32_t invariant = WC_NOT_FLATTENED;
      for (uint32_t v = 0; made && v < flat.var_count; v++) {
         const struct wc_flat_var *var = &flat.vars[v];
         if (var->mode == WC_VAR_OUTPUT && var->builtin == WC_BUILTIN_NONE && var->location == location)
            invariant = var->invariant;
      }
      fact(facts, invariant);
   }
   wc_flat_free(&flat);
}

/* The outputs of a program handed over: an exact sum; arithmetic not exact; a vector of one exact component; a choice
 * of an exact value, by a condition and by a branch; two values a loop exchanges, neither exact; one of two stores
 * exact, the first and the second; an attribute as it is; arithmetic not exact on a value that is. Then those of a program whose outputs still have their
 * variables: an exact sum not declared invariant, and arithmetic not exact declared so. */
static void
invariance_facts(struct facts *facts)
{
   nir_builder b = handed_over();
   nir_def *exact = exact_sum(&b);
   nir_def *plain = plain_product(&b);
   nir_def *chosen = nir_flt(&b, nir_channel(&b, attribute(&b, 2), 0), nir_imm_float(&b, 0.5));
   written(&b, exact, VARYING_SLOT_VAR0, 0);
   written(&b, plain, VARYING_SLOT_VAR1, 0);
   written(&b, nir_vec4(&b, nir_channel(&b, plain, 0), nir_channel(&b, plain, 1), nir_channel(&b, exact, 2), nir_channel(&b, plain, 3)), VARYING_SLOT_VAR2, 0);
   written(&b, nir_bcsel(&b, chosen, plain, exact), VARYING_SLOT_VAR3, 0);
   nir_if *branch = nir_push_if(&b, chosen);
   nir_def *of_then = exact_sum(&b);
   nir_push_else(&b, branch);
   nir_def *of_else = plain_product(&b);
   nir_pop_if(&b, branch);
   written(&b, nir_if_phi(&b, of_then, of_else), VARYING_SLOT_VAR4, 0);
   nir_variable *one = nir_local_variable_create(b.impl, glsl_vec4_type(), "one");
   nir_variable *other = nir_local_variable_create(b.impl, glsl_vec4_type(), "other");
   nir_store_var(&b, one, attribute(&b, 0), 0xf);
   nir_store_var(&b, other, attribute(&b, 1), 0xf);
   nir_loop *loop = nir_push_loop(&b);
   nir_def *held = nir_load_var(&b, one);
   nir_store_var(&b, one, nir_load_var(&b, other), 0xf);
   nir_store_var(&b, other, held, 0xf);
   nir_break_if(&b, nir_flt(&b, nir_channel(&b, held, 0), nir_imm_float(&b, 0.5)));
   nir_pop_loop(&b, loop);
   written(&b, nir_load_var(&b, one), VARYING_SLOT_VAR5, 0);
   written(&b, nir_channel(&b, exact, 0), VARYING_SLOT_VAR6, 0);
   written(&b, nir_channel(&b, plain, 1), VARYING_SLOT_VAR6, 1);
   written(&b, nir_channel(&b, plain, 0), VARYING_SLOT_VAR7, 0);
   written(&b, nir_channel(&b, exact, 1), VARYING_SLOT_VAR7, 1);
   written(&b, attribute(&b, 0), VARYING_SLOT_VAR8, 0);
   written(&b, nir_fmul(&b, exact, attribute(&b, 2)), VARYING_SLOT_VAR9, 0);
   invariant_facts(facts, &b, 10);
   b = handed_over();
   nir_variable *undeclared = nir_variable_create(b.shader, nir_var_shader_out, glsl_vec4_type(), "undeclared");
   undeclared->data.location = VARYING_SLOT_VAR0;
   nir_variable *declared = nir_variable_create(b.shader, nir_var_shader_out, glsl_vec4_type(), "declared");
   declared->data.location = VARYING_SLOT_VAR1;
   declared->data.invariant = true;
   written(&b, exact_sum(&b), VARYING_SLOT_VAR0, 0);
   written(&b, plain_product(&b), VARYING_SLOT_VAR1, 0);
   invariant_facts(facts, &b, 2);
}

/* What the second stream of `wc_streaming` captures: the position; the layer, which the route places neither at a
 * location nor as the position; the point size, with generic locations left, with none, and as the first of the two. */
enum { WC_STREAMS_POSITION, WC_STREAMS_LAYER, WC_STREAMS_POINT_SIZE, WC_STREAMS_POINT_SIZE_NO_LOCATION_LEFT, WC_STREAMS_POINT_SIZE_FIRST };

/* A vertex program handed over for a driver to own, NULL when memory ran out: its position an exact sum, and what
 * OpenGL's captured variables (OpenGL 4.6 11.1.2.1) stream: the second and third components of the generic output 1
 * to buffer 1 at byte 8 of 16, then `what`, whole, to buffer 0 at byte 4 of 20. */
struct nir_shader *
wc_streaming(uint32_t what)
{
   nir_builder b = handed_over();
   nir_def *size = nir_channel(&b, attribute(&b, 2), 0);
   written(&b, exact_sum(&b), VARYING_SLOT_POS, 0);
   written(&b, size, VARYING_SLOT_PSIZ, 0);
   nir_store_output(&b, nir_f2u32(&b, size), nir_imm_int(&b, 0), .write_mask = 1, .src_type = nir_type_uint32,
                    .io_semantics = {.location = VARYING_SLOT_LAYER, .num_slots = 1});
   const unsigned generics = what == WC_STREAMS_POINT_SIZE_NO_LOCATION_LEFT ? WC_GENERIC_SLOTS : 2;
   for (unsigned at = 0; at < generics; at++)
      written(&b, plain_product(&b), VARYING_SLOT_VAR0 + at, 0);
   nir_shader_gather_info(b.shader, nir_shader_get_entrypoint(b.shader));
   nir_recompute_io_bases(b.shader, nir_var_shader_in | nir_var_shader_out);
   const gl_varying_slot slot = what == WC_STREAMS_POSITION ? VARYING_SLOT_POS
                                : what == WC_STREAMS_LAYER  ? VARYING_SLOT_LAYER
                                                            : VARYING_SLOT_PSIZ;
   nir_xfb_info *xfb = rzalloc_size(b.shader, nir_xfb_info_size(2));
   if (!xfb) {
      ralloc_free(b.shader);
      return NULL;
   }
   xfb->output_count = 2;
   const unsigned captured = what == WC_STREAMS_POINT_SIZE_FIRST ? 0 : 1;
   xfb->outputs[1 - captured] = (nir_xfb_output_info){.buffer = 1, .offset = 8, .location = VARYING_SLOT_VAR1, .component_mask = 0x6, .component_offset = 1};
   xfb->outputs[captured] = (nir_xfb_output_info){.buffer = 0, .offset = 4, .location = slot, .component_mask = what == WC_STREAMS_POSITION ? 0xf : 0x1};
   xfb->buffers_written = 0x3;
   xfb->streams_written = 0x1;
   b.shader->xfb_info = xfb;
   b.shader->info.xfb_stride[0] = 5;
   b.shader->info.xfb_stride[1] = 4;
   return b.shader;
}

/* Writes to `out` (room for `room` numbers) each fact above in its order, then the GLSL front's stream limits; returns
 * how many there are (each past `room` not written). */
uint32_t
wc_flat_facts(uint32_t *out, uint32_t room)
{
   wc_init();
   struct facts facts = {.out = out, .room = room};
   type_facts(&facts);
   tex_facts(&facts);
   intrinsic_facts(&facts);
   refused_facts(&facts);
   deref_facts(&facts);
   stage_facts(&facts);
   declaration_facts(&facts);
   invariance_facts(&facts);
   uint32_t limits[WC_GLSL_STREAM_LIMITS];
   const bool read = wc_glsl_stream_limits(limits, WC_GLSL_STREAM_LIMITS) == WC_GLSL_STREAM_LIMITS;
   for (unsigned k = 0; k < WC_GLSL_STREAM_LIMITS; k++)
      fact(&facts, read ? limits[k] : WC_NOT_FLATTENED);
   wc_finish();
   return facts.at;
}

/* The allocations a test of the refusals makes in turn. */
#define WC_REFUSAL_ALLOCATIONS 4

/* For each count from 0 to WC_REFUSAL_ALLOCATIONS - 1, then for none (-1): the place among WC_REFUSAL_ALLOCATIONS
 * allocations in turn of the one refused (WC_REFUSAL_ALLOCATIONS when none is). */
static void
refusal_facts(struct facts *facts)
{
   for (int64_t count = 0; count <= WC_REFUSAL_ALLOCATIONS; count++) {
      wc_refuse_allocation(count < WC_REFUSAL_ALLOCATIONS ? count : -1);
      void *made[WC_REFUSAL_ALLOCATIONS];
      uint32_t refused = WC_REFUSAL_ALLOCATIONS;
      for (uint32_t at = 0; at < WC_REFUSAL_ALLOCATIONS; at++) {
         made[at] = wc_malloc(1);
         if (!made[at] && refused == WC_REFUSAL_ALLOCATIONS)
            refused = at;
      }
      for (uint32_t at = 0; at < WC_REFUSAL_ALLOCATIONS; at++)
         free(made[at]);
      wc_refuse_allocation(-1);
      fact(facts, refused);
   }
}

/* A geometry program of points (emits not counted) writing the position and a two-slot generic output, at the offset
 * `offset` of that output. */
static nir_shader *
points_writing_at(nir_def *(*offset)(nir_builder *b))
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_GEOMETRY, wc_compiler_options(), "points");
   b.shader->info.io_lowered = true;
   b.shader->info.gs.input_primitive = MESA_PRIM_POINTS;
   b.shader->info.gs.output_primitive = MESA_PRIM_POINTS;
   b.shader->info.gs.vertices_in = 1;
   b.shader->info.gs.vertices_out = 1;
   b.shader->info.gs.invocations = 1;
   b.shader->info.gs.active_stream_mask = 1;
   nir_store_output(&b, nir_imm_vec4(&b, 0.0, 0.0, 0.0, 1.0), nir_imm_int(&b, 0), .write_mask = 0xf,
                    .src_type = nir_type_float32, .io_semantics = {.location = VARYING_SLOT_POS, .num_slots = 1});
   nir_store_output(&b, nir_imm_vec4(&b, 1.0, 1.0, 1.0, 1.0), offset(&b), .write_mask = 0xf,
                    .src_type = nir_type_float32, .io_semantics = {.location = VARYING_SLOT_VAR0, .num_slots = 2});
   nir_emit_vertex(&b, 0);
   nir_end_primitive(&b, 0);
   nir_shader_gather_info(b.shader, nir_shader_get_entrypoint(b.shader));
   return b.shader;
}

/* The second slot of a two-slot output, known when the program is made. */
static nir_def *
second_slot(nir_builder *b)
{
   return nir_imm_int(b, 1);
}

/* An offset known only when the program runs: the primitive's number, odd or even. */
static nir_def *
run_time_slot(nir_builder *b)
{
   return nir_iand_imm(b, nir_load_primitive_id(b), 1);
}

/* The steps the bridge refuses for a program only the OpenGL driver's own NIR is (no front end makes one): squares of a
 * geometry program of points whose emits are counted (Mesa's nir_lower_gs_intrinsics makes them), and the pass-through
 * programs of a vertex program using storage that writes an output at an offset known only when run. Each: 1 when the
 * step gave no program back. Then squares of a geometry program of points writing an output at an offset known only
 * when run (1 when refused), and, beside it, of the same program writing at an offset known when made (1 when made). */
static void
driver_refusal_facts(struct facts *facts)
{
   nir_builder b = nir_builder_init_simple_shader(MESA_SHADER_GEOMETRY, wc_compiler_options(), "counted");
   b.shader->info.io_lowered = true;
   b.shader->info.gs.input_primitive = MESA_PRIM_POINTS;
   b.shader->info.gs.output_primitive = MESA_PRIM_POINTS;
   b.shader->info.gs.vertices_out = 1;
   nir_store_output(&b, nir_imm_vec4(&b, 0.0, 0.0, 0.0, 1.0), nir_imm_int(&b, 0), .write_mask = 0xf,
                    .src_type = nir_type_float32, .io_semantics = {.location = VARYING_SLOT_POS, .num_slots = 1});
   nir_emit_vertex_with_counter(&b, nir_imm_int(&b, 0), nir_imm_int(&b, 0), .stream_id = 0);
   nir_end_primitive_with_counter(&b, nir_imm_int(&b, 1), nir_imm_int(&b, 1), .stream_id = 0);
   nir_shader *squares = wc_nir_geometry_squares(b.shader, 1, 64.0f, 0);
   fact(facts, squares == NULL);
   ralloc_free(squares);
   ralloc_free(b.shader);
   b = nir_builder_init_simple_shader(MESA_SHADER_VERTEX, wc_compiler_options(), "indexed");
   b.shader->info.io_lowered = true;
   b.shader->info.num_ssbos = 1;
   nir_store_output(&b, nir_imm_vec4(&b, 0.0, 0.0, 0.0, 1.0), nir_imm_int(&b, 0), .write_mask = 0xf,
                    .src_type = nir_type_float32, .io_semantics = {.location = VARYING_SLOT_POS, .num_slots = 1});
   nir_store_output(&b, nir_imm_vec4(&b, 1.0, 1.0, 1.0, 1.0), nir_load_vertex_id(&b), .write_mask = 0xf,
                    .src_type = nir_type_float32, .io_semantics = {.location = VARYING_SLOT_VAR0, .num_slots = 2});
   nir_shader_gather_info(b.shader, nir_shader_get_entrypoint(b.shader));
   nir_shader *made[WC_PASS_THROUGH_INPUTS];
   const bool passes_through = wc_nir_storage_pass_through(b.shader, made);
   bool none = passes_through;
   for (unsigned i = 0; i < WC_PASS_THROUGH_INPUTS; i++) {
      none = none && !made[i];
      ralloc_free(made[i]);
   }
   fact(facts, none);
   ralloc_free(b.shader);
   nir_shader *const programs[] = {points_writing_at(run_time_slot), points_writing_at(second_slot)};
   for (unsigned i = 0; i < ARRAY_SIZE(programs); i++) {
      /* (gl_PointCoord at the fourth generic slot, which neither program writes.) */
      squares = wc_nir_geometry_squares(programs[i], 3, 64.0f, 0);
      fact(facts, i == 0 ? squares == NULL : squares != NULL);
      ralloc_free(squares);
      ralloc_free(programs[i]);
   }
}

/* Writes to `out` (room for `room` numbers) the refusal facts above in their order; returns how many there are. */
uint32_t
wc_refusal_facts(uint32_t *out, uint32_t room)
{
   wc_init();
   struct facts facts = {.out = out, .room = room};
   refusal_facts(&facts);
   driver_refusal_facts(&facts);
   wc_finish();
   return facts.at;
}

/* LeakSanitizer's check of the memory nothing reaches, linked only into a program built with it. */
extern int __lsan_do_recoverable_leak_check(void) __attribute__((weak));

/* Whether memory nothing reaches is left now (1, with LeakSanitizer's report printed), 0 when none is or the program
 * is built without LeakSanitizer. */
uint32_t
wc_leaks_now(void)
{
   return __lsan_do_recoverable_leak_check && __lsan_do_recoverable_leak_check() ? 1 : 0;
}

/* SPIR-V assembly as words for Vulkan 1.3 (SPIRV-Tools' assembler), written to `out` (room for `room`); returns how many
 * words, 0 when the text does not assemble or does not fit. */
uint32_t
wc_spirv_assembled(const char *text, uint32_t *out, uint32_t room)
{
   spv_context context = spvContextCreate(SPV_ENV_VULKAN_1_3);
   if (!context)
      return 0;
   spv_binary binary = NULL;
   spv_diagnostic diagnostic = NULL;
   uint32_t count = 0;
   if (spvTextToBinary(context, text, strlen(text), &binary, &diagnostic) == SPV_SUCCESS && binary->wordCount <= room) {
      memcpy(out, binary->code, binary->wordCount * sizeof(*out));
      count = (uint32_t)binary->wordCount;
   }
   spvBinaryDestroy(binary);
   spvDiagnosticDestroy(diagnostic);
   spvContextDestroy(context);
   return count;
}

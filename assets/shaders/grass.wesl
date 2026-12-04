import bevy_pbr::render::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var pbr = pbr_input_from_standard_material(in, front);
    var colour = pbr.material.base_color;
    if (pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        // Thin, folded blades transmit light. Both sides mostly follow the canopy normal,
        // with a little of the authored crease to pick out a stem or a bent leaf.
        let face = pbr.N * select(-1.0, 1.0, pbr.N.y >= 0.0);
        pbr.N = normalize(vec3<f32>(0.0, .74, 0.0) + .36 * face);
        pbr.world_normal = pbr.N;
        colour = apply_pbr_lighting(pbr);
    }
    return main_pass_post_lighting_processing(pbr, colour);
}

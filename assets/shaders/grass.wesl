import bevy_pbr::render::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

fn meadow_hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(.1031, .1030, .0973));
    q += vec3<f32>(dot(q, q.yzx + vec3<f32>(33.33)));
    return fract((q.x + q.y) * q.z);
}

fn meadow_patch(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let uv = fract(p);
    let fade = uv * uv * (vec2<f32>(3.) - 2. * uv);
    return mix(mix(meadow_hash(cell), meadow_hash(cell + vec2<f32>(1., 0.)), fade.x),
               mix(meadow_hash(cell + vec2<f32>(0., 1.)), meadow_hash(cell + vec2<f32>(1.)), fade.x), fade.y);
}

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
        let ground = in.world_position.xz;
        let variation = .72 * meadow_patch(ground * .38) + .28 * meadow_patch(ground * 1.11 + vec2<f32>(13.));
        let tip = smoothstep(.08, .53, in.world_position.y);
        let shade = mix(vec3<f32>(.76, .86, .88), vec3<f32>(1.13, 1.05, .91), variation);
        pbr.material.base_color = vec4<f32>(colour.rgb * shade * mix(.91, 1.09, tip), colour.a);
        colour = apply_pbr_lighting(pbr);
    }
    return main_pass_post_lighting_processing(pbr, colour);
}

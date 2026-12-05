import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> phase: vec4<f32>;

// Glints over the village and mountain water, and translucent tidal water over coastal silt.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seconds = phase.x;
    let p = in.uv * 2.0 - 1.0;
    let seed = in.uv_b.y;

    // Fold short streaks across the current. World-space travel keeps the highlights
    // moving downstream as the creek bends and drops over the edge of the pasture.
    let downstream = in.world_position.z * 1.05 - seconds * 0.60;
    let bowed = downstream + .18 * (p.x - .30) * (p.x - .30) + seed * .34;
    let line = abs(fract(bowed) - .5);
    let aa = clamp(fwidth(bowed), .009, .09);
    let side = .36 * sin(floor(bowed) * 2.36 + seed * 5.2);
    let end = 1.0 - smoothstep(.16, .69, abs(p.x - side));
    let bank = 1.0 - smoothstep(.68, 1.0, max(abs(p.x),abs(p.y)));
    let glint = (1.0 - smoothstep(.016, .034 + aa, line)) * end * bank;

    // Each falling jet dimples its own pool and sends an asymmetric ring outwards.
    let age = fract(seconds * .79 + seed);
    let radius = length(p);
    let spread = abs(radius - (.09 + .84 * age));
    let rim = 1.0 - smoothstep(.045, .075 + min(.18, fwidth(radius)), spread);
    let light = .81 + .19 * sin(p.x*3.4 - p.y*2.7 + seed*6.28);
    let dimple = (1.0 - smoothstep(.04,.20,radius)) * (.19 + .15*cos(age*6.283));
    let circles = rim * sin(age * 3.14159) * light + dimple;

    if in.uv_b.x > 2.5 {
        // Blue reflected sky and a broken band of evening light lead the eye out from the jetty.
        let xz = in.world_position.xz;
        let swell = xz.y*1.72 + .19*sin(xz.x*1.51 + seconds*.51) - seconds*.43;
        let crest = 1.0 - smoothstep(.015,.070+min(.12,fwidth(swell)),abs(fract(swell)-.52));
        let broken = smoothstep(.15,.83,cos(xz.x*2.7 + floor(swell)*1.61 - seconds*.22));
        let reflection = exp(-abs(xz.x - 3.2 + sin(xz.y*.41)*.8)*.26);
        let shore = smoothstep(.30,1.,p.y);
        let blue = mix(vec3<f32>(.095,.32,.38),vec3<f32>(.17,.43,.42),shore);
        let dusk = phase.y;
        let bed = mix(blue,vec3<f32>(.16,.27,.39)+reflection*vec3<f32>(.17,.062,.015),dusk);
        let sparkle = mix(vec3<f32>(.32,.50,.46),vec3<f32>(.98,.54,.24),dusk*reflection);
        return vec4<f32>(bed+sparkle*crest*broken,.85);
    }

    if in.uv_b.x > 1.5 {
        // Shallow grey-green water over the silt. Narrow wavelets move across the deeper centre.
        let xz = in.world_position.xz;
        let edge = smoothstep(.69, 1.0, max(abs(p.x), abs(p.y)));
        let swell = xz.y * 1.26 + .20 * sin(xz.x * 1.9 - seconds * .49) - seconds * .45;
        let crest = 1.0 - smoothstep(.025,.081,abs(fract(swell)-.52));
        let broken = smoothstep(.15,.83,sin(xz.x*3.1 + floor(swell)*1.6));
        let depths = mix(vec3<f32>(.22,.42,.40), vec3<f32>(.41,.51,.42),edge);
        return vec4<f32>(depths + vec3<f32>(.19,.24,.21)*crest*broken,.91-edge*.12);
    }

    let alpha = mix(glint * .79, circles * .87 * phase.z, in.uv_b.x);
    return vec4<f32>(.61, .86, .80, alpha);
}

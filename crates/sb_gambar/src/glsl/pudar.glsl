// Peralihan tingkat rincian: yang satu menghilang tepat di titik yang lain muncul.
float ayak(){ return fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(0.06711056,0.00583715)))); }
bool hilang(float f){ return f<0.0 ? ayak()<-f : (f<1.0&&ayak()>=f); }

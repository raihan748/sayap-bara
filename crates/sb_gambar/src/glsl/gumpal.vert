layout(location=0) in vec4 aP; layout(location=1) in vec4 aQ; out vec2 vQ; flat out vec4 vA; flat out float vZ; out vec2 vG;
void main(){ vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vQ=q*1.25; vA=aQ; vZ=aP.z; gl_Position=vec4(aP.xy+q*1.25*aP.w*vec2(0.62,1.0),0.0,1.0); gl_Position.y*=1.18; vG=gl_Position.xy; }

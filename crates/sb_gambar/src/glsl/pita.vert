layout(location=0) in vec4 aP; layout(location=1) in vec4 aQ; out vec4 vQ; out vec3 vR;
void main(){ vQ=aQ; vR=aP.xyz-uKam.xyz; gl_Position=uVP*vec4(aP.xyz,1.0); }

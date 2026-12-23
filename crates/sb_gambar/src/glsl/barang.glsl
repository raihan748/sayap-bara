// Titik model Blender dan letak salinannya.
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aW; layout(location=3) in vec2 aU;
layout(location=4) in vec4 aI; layout(location=5) in vec4 aJ;
uniform vec4 uKecil, uBesar;
vec3 lokal(){ return uKecil.xyz+aP.xyz*uBesar.xyz; }
vec3 hadap(vec3 v){ return vec3(v.x*aJ.x+v.z*aJ.y,v.y,-v.x*aJ.y+v.z*aJ.x); }

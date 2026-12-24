in vec2 vU; flat in vec4 vJ; in float vA; in vec3 vR; out vec4 oC;
uniform vec4 uTerang; // y: pengali pendar
// Keluaran sudah dikalikan alfa; alfanya sekaligus kekuatan bloom.
void main(){
  float r=length(vU); if(r>1.0) discard; float tepi=smoothstep(1.0,0.55,r);
  if(vJ.x>0.5){ float k=exp(-r*r*11.0)+exp(-r*r*70.0); vec3 c=mix(vec3(1.0,0.62,0.18),vec3(1.0,0.93,0.62),exp(-r*r*40.0)); k*=vA*tepi; oC=vec4(c*min(k,1.0),min(k*0.8,1.0)); return; }
  // pendar pelita; kertasnya sendiri model dari Blender, lihat pelita.frag
  vec2 p=vU*4.0; vec3 sinar=vJ.y>0.5?vec3(0.30,0.55,1.0):vec3(1.0,0.50,0.14);
  float halo=(exp(-dot(p,p)*0.55)*0.55+exp(-dot(p,p)*0.16)*0.22)*vJ.w*tepi*uTerang.y*vA*exp(-length(vR)*uPijar.w*0.10);
  oC=vec4(sinar*halo,clamp(halo*0.45,0.0,1.0));
}

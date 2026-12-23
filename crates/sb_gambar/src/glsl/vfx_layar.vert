uniform float uRagam;
void main(){
  vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2)*2.0-1.0;
  // kelir diletakkan tepat di depan bidang jauh: di belakang semua benda padat, di depan langit kosong
  gl_Position=vec4(p,uRagam>0.5?0.99996:0.0,1.0);
}

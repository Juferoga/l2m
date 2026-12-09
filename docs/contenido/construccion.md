# Cómo se construyó

<p class="l2m-eyebrow">Diecisiete pasos del motor · 2.0.0 → 3.5.0</p>

Legacy2Modern creció en diecisiete pasos del motor, y cada uno se midió igual que el anterior. El arnés diferencial compara la salida del programa original con la de su traducción, las suites del API (Java), del worker (Rust) y del front (Angular) cuentan las pruebas, y un corpus de repositorios públicos dice cuánto código real se reconoce.

Los pasos 1 a 9 se hicieron en local, antes de que existiera el repositorio; el 6 de diciembre se organizaron en commits y PR ([Sobre el historial](https://github.com/Juferoga/l2m#sobre-el-historial)). Los pasos 10 a 17 entraron cada uno por su PR.

## Paso a paso

<ol class="l2m-pasos">
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 1</span><span class="l2m-paso__v">2.0.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Arranca el arnés diferencial: once programas contra cuatro destinos, comparando la salida del original con la de cada traducción. Coincidían 15 de 44.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>15/44</strong><em>34,1 %</em></li>
<li><span>Java</span><strong>58</strong><em>=</em></li>
<li><span>Rust</span><strong>51</strong><em>primera</em></li>
<li><span>Angular</span><strong>55</strong><em>+6</em></li>
</ul>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 2</span><span class="l2m-paso__v">2.1.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Con la lista de diferencias en la mano se corrigen siete bugs y los 44 casos pasan: el logger de Go, un pánico en units Delphi, copybooks con subíndice, decimales, <code>DISPLAY</code> con <code>PIC</code>, <code>MOVE</code> a <code>PIC X</code> y <code>Round</code>/<code>FloatToStr</code> de Delphi.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>44/44</strong><em>+29</em></li>
</ul>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 3</span><span class="l2m-paso__v">2.1.0+rust</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Rust entra como quinto destino junto con <code>GRANDES.cbl</code>. El arnés pasa de 44 a 60 casos y encuentra el primer fallo serio: Go desbordaba <code>int64</code> en silencio.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>59/60</strong><em>+15</em></li>
<li><span>Proyectos</span><strong>8/10</strong><em>Rust aún sin modo proyecto</em></li>
<li><span>Rust</span><strong>54</strong><em>+3</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--error">Decimales</span><code>INTERES</code> de <code>GRANDES.cbl</code> en Go: se esperaba <code>121932839509221.16</code> y salía <code>000000138817998.98</code>.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 4</span><span class="l2m-paso__v">3.0.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Decimales exactos en todos los destinos, con <code>ESTRES.cbl</code> (300 operaciones) y <code>TRUNCA.cbl</code> para ponerlos a prueba. El modo proyecto alcanza a Rust y el corpus público se mide por primera vez.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>70/70</strong><em>+11</em></li>
<li><span>Proyectos</span><strong>10/10</strong><em>+2</em></li>
<li><span>Java</span><strong>162</strong><em>+104</em></li>
<li><span>Rust</span><strong>65</strong><em>+11</em></li>
<li><span>Angular</span><strong>92</strong><em>+37</em></li>
<li><span>Corpus COBOL</span><strong>48,8 %</strong><em>primera</em></li>
<li><span>Corpus Delphi</span><strong>36,6 %</strong><em>primera</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Decimales</span>El caso de <code>GRANDES.cbl</code> en Go da el resultado esperado.</p>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--error">Seguridad</span>Dos revisiones. La primera halla 2 altas, 4 medias y 9 bajas, entre ellas una inyección en Java vía <code>\u000a</code> en comentarios <code>TODO</code> que llegó a imprimir <code>PWNED</code> y una bomba de <code>COPY</code> de 4,2 GB. La segunda, 2 altas, 3 medias y 9 bajas: <code>-(-x)</code> salía como <code>--x</code> y decrementaba la variable en Java y Node.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 5</span><span class="l2m-paso__v">3.0.1</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Se cierran los hallazgos de ambas revisiones, salvo la CSP del front, que queda pendiente por decisión. En el corpus, el parser acepta nombres <code>END-</code> de usuario y cualquier carácter en el área de secuencia.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>70/70</strong><em>=</em></li>
<li><span>Java</span><strong>177</strong><em>+15</em></li>
<li><span>Rust</span><strong>72</strong><em>+7</em></li>
<li><span>Corpus COBOL</span><strong>71,8 %</strong><em>+23,0</em></li>
<li><span>Proyectos del corpus</span><strong>47/52</strong><em>+7</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Rendimiento</span>La bomba de <code>COPY</code> por programa pasa de 4300 MB y 30 s a 18 MB y 0,05 s; la de proyecto (80×70), de 1100 MB y 133 s a 132 MB y 0,75 s.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 6</span><span class="l2m-paso__v">3.0.2</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">El corpus marca qué falta: <code>SET TO ENTRY</code>, literales X/Z/N, <code>PERFORM UNTIL EXIT</code> y <code>{$IFDEF}</code> de Delphi. CobolCraft pasa de 60,2 % a 92,6 %.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>70/70</strong><em>=</em></li>
<li><span>Corpus COBOL</span><strong>77,5 %</strong><em>+5,7</em></li>
<li><span>Corpus Delphi</span><strong>40,6 %</strong><em>+4,0</em></li>
</ul>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 7</span><span class="l2m-paso__v">3.0.3</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Primero el parser tolera Delphi moderno (atributos, métodos anónimos, <code>reference to</code>, genéricos); aquí ok significa reconocido, no traducido. Luego COBOL gana <code>CALL</code> en archivo suelto, 17 funciones intrínsecas, <code>STRING</code>/<code>UNSTRING</code> y <code>VALUE ALL</code>, con <code>INTRINSECAS.cbl</code> y <code>CADENAS.cbl</code> en el arnés.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>80/80</strong><em>+10</em></li>
<li><span>Corpus COBOL</span><strong>78,4 %</strong><em>+0,9</em></li>
<li><span>Corpus Delphi</span><strong>92,2 %</strong><em>+51,6</em></li>
<li><span>Reglas</span><strong>23</strong></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Robustez</span>Prueba de caos con 200 trabajos matando API, worker y Valkey: 0 perdidos y 0 procesados dos veces. Dos se retomaron por lease y los 5 duplicados del cliente se cierran con <code>Idempotency-Key</code>.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 8</span><span class="l2m-paso__v">3.0.4</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Las clases Delphi simples se traducen de verdad: herencia, <code>virtual</code>/<code>override</code> con despacho real y propiedades. Entran <code>CLASES.pas</code> y <code>POLIMORFISMO.pas</code>, y se corrigen 12 pánicos de modo proyecto en horse.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>90/90</strong><em>+10</em></li>
<li><span>Proyectos</span><strong>10/10</strong><em>=</em></li>
</ul>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 9</span><span class="l2m-paso__v">3.0.5</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase"><code>EXEC SQL</code> se traduce a consultas parametrizadas, con <code>SELECT</code>, <code>INSERT</code>, <code>UPDATE</code>, <code>DELETE</code> y cursores. Los bloques sin traducir bajan de 9 a 3 en carddemo, de 31 a 10 en el curso y de 57 a 35 en proleap.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>90/90</strong><em>=</em></li>
<li><span>Java</span><strong>294</strong><em>+117</em></li>
<li><span>Rust</span><strong>114</strong><em>+42</em></li>
<li><span>Angular</span><strong>178</strong><em>+86</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Carga</span>Con k6 en un generador aparte contra el servidor de pruebas, la caché fría sube de 46,6 a 278,3 trabajos/s al llevar la concurrencia del worker de 1 a 16, sin trabajos fallidos. Con caché caliente, 389 peticiones/s sin errores.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 10</span><span class="l2m-paso__v">3.0.6</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase"><code>COPY … REPLACING</code> se aplica al expandir el copybook en modo proyecto: pseudo-texto, palabras y literales, <code>LEADING</code> y <code>TRAILING</code>, y etiquetas <code>:TAG:</code> dentro de nombres y de <code>PIC</code>. Entra el proyecto <code>transferencias-cobol</code>, que con el motor 3.0.5 daba 0 de 5 (<a href="https://github.com/Juferoga/l2m/pull/97">#97</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>90/90</strong><em>=</em></li>
<li><span>Proyectos</span><strong>15/15</strong><em>+5</em></li>
<li><span>Rust</span><strong>131</strong><em>+17</em></li>
<li><span>Angular</span><strong>183</strong><em>+5</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>Los avisos de <code>REPLACING</code> sin aplicar bajan de 403 a 0 y las sentencias traducidas en proyectos suben de 13 231 a 13 464, sin cambiar ningún estado.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 11</span><span class="l2m-paso__v">3.0.7</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase"><code>CALL</code> dinámico en modo proyecto. Si la variable solo recibe literales, el <code>CALL</code> se despacha entre esos programas; si no, por tabla entre los programas del proyecto que aceptan esos parámetros, con el warning nuevo <code>COBOL-CALL-DYNAMIC</code>. Entra el proyecto <code>despacho-cobol</code> (<a href="https://github.com/Juferoga/l2m/pull/98">#98</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>90/90</strong><em>=</em></li>
<li><span>Proyectos</span><strong>20/20</strong><em>+5</em></li>
<li><span>Rust</span><strong>133</strong><em>+2</em></li>
<li><span>Códigos de warning</span><strong>22</strong><em>+1</em></li>
</ul>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 12</span><span class="l2m-paso__v">3.0.8</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Interfaces y clases genéricas de Delphi. Una interfaz sale como <code>interface</code> en Java, clase abstracta en Python y Node, interfaz nativa de despacho en Go y despacho por etiqueta en Rust; cada uso concreto de una clase genérica se copia como un tipo propio (<code>TPar&lt;Integer&gt;</code> pasa a <code>ParInteger</code>). Entra <code>INTERFACES.pas</code> al arnés (<a href="https://github.com/Juferoga/l2m/pull/102">#102</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>95/95</strong><em>+5</em></li>
<li><span>Proyectos</span><strong>20/20</strong><em>=</em></li>
<li><span>Rust</span><strong>135</strong><em>+2</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>La cobertura media de horse pasa de 0,145 a 0,161 y la de DMVCFramework de 0,096 a 0,110; los avisos <code>DELPHI-CLASS</code> por interfaces en Java bajan de 285 a 127.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 13</span><span class="l2m-paso__v">3.1.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Archivos <code>LINE SEQUENTIAL</code> con <code>OPEN</code>, <code>READ … AT END</code>, <code>WRITE</code>, <code>CLOSE</code> y <code>FILE STATUS</code>, con la regla nueva <code>COBOL-FILE</code> (<a href="https://github.com/Juferoga/l2m/pull/157">#157</a>); <code>NUMVAL</code> exacto desde el texto y <code>TEST-NUMVAL</code> (<a href="https://github.com/Juferoga/l2m/pull/154">#154</a>); nivel 88 con subíndice (<a href="https://github.com/Juferoga/l2m/pull/147">#147</a>), <code>VALUE</code> en <code>OCCURS</code> (<a href="https://github.com/Juferoga/l2m/pull/150">#150</a>) y el choque de nombres en Go (<a href="https://github.com/Juferoga/l2m/pull/163">#163</a>). Entra el proyecto <code>calculo-cobol</code> al arnés.</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>115/115</strong><em>+20</em></li>
<li><span>Proyectos</span><strong>25/25</strong><em>+5</em></li>
<li><span>Rust</span><strong>183</strong><em>+48</em></li>
<li><span>Reglas</span><strong>25</strong><em>+1</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>85,6 % de archivos ok en los 7 repos de siempre (antes 83,2 %) y 0 pánicos y 0 timeouts en 21 repos, con los 14 del corpus ampliado.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 14</span><span class="l2m-paso__v">3.2.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Referencias a grupos completos (<a href="https://github.com/Juferoga/l2m/pull/191">#191</a>), <code>REDEFINES</code> con almacenamiento compartido (<a href="https://github.com/Juferoga/l2m/pull/190">#190</a>), <code>GO TO</code> dentro de una sección como máquina de estados (<a href="https://github.com/Juferoga/l2m/pull/192">#192</a>), <code>ACCEPT</code> desde la entrada estándar (<a href="https://github.com/Juferoga/l2m/pull/186">#186</a>), archivos de registro fijo (<a href="https://github.com/Juferoga/l2m/pull/188">#188</a>) y <code>SCREEN SECTION</code> como pendiente bloqueante (<a href="https://github.com/Juferoga/l2m/pull/187">#187</a>). Free Pascal en modo <code>objfpc</code> (<a href="https://github.com/Juferoga/l2m/pull/189">#189</a>) y métodos de clases Delphi que heredan de algo no traducible (<a href="https://github.com/Juferoga/l2m/pull/202">#202</a>). <code>--display stdout</code> como opción (<a href="https://github.com/Juferoga/l2m/pull/195">#195</a>) y la lógica común de los cinco emisores en un módulo (<a href="https://github.com/Juferoga/l2m/pull/196">#196</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>120/120</strong><em>+5</em></li>
<li><span>Proyectos</span><strong>25/25</strong><em>=</em></li>
<li><span>Rust</span><strong>245</strong><em>+62</em></li>
<li><span>Códigos de warning</span><strong>23</strong><em>+1</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>Corpus ampliado de 68,7 % a 85,7 % de archivos ok (fpPS4 de 39,1 % a 88,2 %). Cobertura media de carddemo de 0,666 a 0,75 y de proleap-tests de 0,655 a 0,756; en Delphi, HeidiSQL de 0,058 a 0,147 y transgui de 0,193 a 0,342. 0 pánicos y 0 timeouts en 21 repos.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 15</span><span class="l2m-paso__v">3.3.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Delphi de negocio. Los tipos que el motor no reconoce pasan a ser opacos en firmas, campos, variables y propiedades (<a href="https://github.com/Juferoga/l2m/pull/229">#229</a>, <a href="https://github.com/Juferoga/l2m/pull/246">#246</a>); herencia entre clases propias, métodos de clase y sobrecarga (<a href="https://github.com/Juferoga/l2m/pull/249">#249</a>); rutinas de la RTL y <code>div</code>/<code>mod</code> como en FPC (<a href="https://github.com/Juferoga/l2m/pull/247">#247</a>), y records como tipos valor, arreglos dinámicos y excepciones reales con <code>try..except</code>, <code>try..finally</code> y <code>raise</code> (<a href="https://github.com/Juferoga/l2m/pull/261">#261</a>). En COBOL, enteros de más de 15 dígitos exactos en Node (<a href="https://github.com/Juferoga/l2m/pull/258">#258</a>) e <code>INITIALIZE</code> con <code>OCCURS</code> (<a href="https://github.com/Juferoga/l2m/pull/260">#260</a>). La salida de <code>DISPLAY</code> y <code>WriteLn</code> se elige en la web y se guarda por job (<a href="https://github.com/Juferoga/l2m/pull/257">#257</a>, <a href="https://github.com/Juferoga/l2m/pull/256">#256</a>), y el corpus suma un tier de negocio con cuatro repos Delphi de facturación, banca y ERP (<a href="https://github.com/Juferoga/l2m/pull/248">#248</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>120/120</strong><em>=</em></li>
<li><span>Proyectos</span><strong>25/25</strong><em>=</em></li>
<li><span>Java</span><strong>416</strong><em>+42</em></li>
<li><span>Rust</span><strong>338</strong><em>+93</em></li>
<li><span>Angular</span><strong>431</strong><em>+73</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>La cobertura global de sentencias Delphi en los repos difíciles pasa de 0,177 a 0,340 y el tier de negocio nuevo queda en 0,258; COBOL se mantiene en 0,839. Ningún pánico ni timeout en 25 repos.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 16</span><span class="l2m-paso__v">3.4.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Las brechas que midió el corpus. En Delphi, <code>TStringList</code>, <code>TList&lt;T&gt;</code>, <code>TObjectList&lt;T&gt;</code> y <code>TDictionary&lt;K,V&gt;</code> de la RTL como colecciones nativas (<a href="https://github.com/Juferoga/l2m/pull/285">#285</a>), <code>TBytes</code>, <code>TDateTime</code> y <code>TGUID</code> (<a href="https://github.com/Juferoga/l2m/pull/282">#282</a>) y las operaciones de bits sobre enteros (<a href="https://github.com/Juferoga/l2m/pull/291">#291</a>). En COBOL, <code>REDEFINES</code> con <code>PIC</code> editada y en <code>LOCAL-STORAGE</code> (<a href="https://github.com/Juferoga/l2m/pull/283">#283</a>). El servicio Java pasa a ser reentrante con una <code>Execution</code> por llamada (<a href="https://github.com/Juferoga/l2m/pull/279">#279</a>) y en Rust los <code>CALL</code> anidados comparten el programa llamado (<a href="https://github.com/Juferoga/l2m/pull/287">#287</a>). Entran al arnés los proyectos <code>cuentas-delphi</code> y <code>contador-cobol</code> (<a href="https://github.com/Juferoga/l2m/pull/286">#286</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>120/120</strong><em>=</em></li>
<li><span>Proyectos</span><strong>35/35</strong><em>+10</em></li>
<li><span>Java</span><strong>416</strong><em>=</em></li>
<li><span>Rust</span><strong>378</strong><em>+40</em></li>
<li><span>Angular</span><strong>431</strong><em>=</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>La cobertura global de sentencias COBOL pasa de 0,839 a 0,879 y los avisos <code>COBOL-REDEFINES</code> de 4022 a 175. Delphi sube de 0,340 a 0,353 en los repos difíciles y de 0,258 a 0,264 en el tier de negocio. Archivos y proyectos ok sin cambios; ningún pánico ni timeout en 25 repos.</p>
</div>
</li>
<li class="l2m-paso">
<div class="l2m-paso__marca"><span class="l2m-paso__n">Paso 17</span><span class="l2m-paso__v">3.5.0</span></div>
<div class="l2m-paso__cuerpo">
<p class="l2m-paso__frase">Las clases entre units de Delphi. En modo proyecto, los archivos que comparten clases, records o interfaces se bajan juntos a un solo programa, con herencia y métodos redefinidos entre units, un orden de <code>initialization</code> como el de Free Pascal y la clase <code>Exception</code> creada una sola vez por grupo (<a href="https://github.com/Juferoga/l2m/pull/295">#295</a>). <code>cuentas-delphi</code> reparte ahora sus clases en cuatro units y entra <code>herencia-units-delphi</code> al arnés. El corpus pasa a medir Delphi en modo proyecto, con la cobertura migrable como cifra oficial (<a href="https://github.com/Juferoga/l2m/pull/298">#298</a>).</p>
<ul class="l2m-paso__cifras">
<li><span>Archivos</span><strong>120/120</strong><em>=</em></li>
<li><span>Proyectos</span><strong>40/40</strong><em>+5</em></li>
<li><span>Java</span><strong>416</strong><em>=</em></li>
<li><span>Rust</span><strong>391</strong><em>+13</em></li>
<li><span>Angular</span><strong>431</strong><em>=</em></li>
</ul>
<p class="l2m-paso__hito"><span class="l2m-etiqueta l2m-etiqueta--ok">Corpus</span>La cobertura migrable de Delphi en modo proyecto pasa de 35,47 % con el motor 3.4.0 a 39,99 % con el 3.5.0 (+4,52 puntos sobre los mismos 1903 archivos), con 11 archivos recuperados y ninguno perdido. En archivo suelto no cambia nada: COBOL 0,879 y Delphi 0,353 y 0,264. Ningún pánico ni timeout en 25 repos.</p>
</div>
</li>
</ol>

Una mejora quedó fuera de un paso concreto: con `PROJECT_FILE_CONCURRENCY=4`, un proyecto sintético de 91 archivos pasa de 287 ms a 142 ms con salida idéntica.

## Evolución

Las gráficas leen [`progreso.json`](progreso/progreso.json), el mismo archivo del que salen las cifras de arriba. Pasa el cursor o el foco sobre cada punto para ver el detalle.

<div class="l2m-progreso" data-src="../progreso/progreso.json">
<p>Las gráficas necesitan JavaScript. Sin él, los datos completos están en <a href="https://docs.l2m.juferoga.pro/progreso/progreso.json">progreso.json</a>: la equivalencia de archivos pasó de 15/44 a 120/120, las pruebas de 107 a 1238 y el corpus COBOL de 48,8 % a 82,0 % de archivos ok.</p>
</div>

## Decisiones

Las elecciones de arquitectura, con lo que se descartó y por qué.

| Tema | Elección | Descartado | Razón |
| --- | --- | --- | --- |
| Motor | Lexer, AST, IR y emisores en Rust | Reemplazo por regex; LLM | Anidamiento, punto COBOL y precedencia; saber qué no se entendió para reportarlo |
| API | Java 21 con Quarkus | Spring Boot; Go | Ecosistema Java de quien mantiene COBOL; arranque rápido, Flyway, Micrometer y OpenTelemetry integrados |
| Base de datos | MySQL 8.4 | PostgreSQL | Pocas tablas y `SKIP LOCKED` para outbox y lease; en Oracle hay MySQL HeatWave administrado gratis y no hay PostgreSQL gratis |
| Cola | Valkey Streams | Amazon SQS | Costo cero en Oracle; grupos de consumidores y reintentos suficientes para el volumen |
| Consistencia | Patrón outbox, lease de 45 s e `Idempotency-Key` | Publicar directo a la cola | Prueba de caos con 0 trabajos perdidos y 0 duplicados |
| Identidad | oauth2-proxy con Google, registro abierto y roles por admin | Authelia con usuarios en archivo; lista blanca de correos | Los evaluadores no comparten su correo por adelantado |
| Nube | Una VM en Google Cloud, con Terraform también para Oracle Always Free | AWS con ECS, RDS y ElastiCache | Unos 59 USD al mes, cubiertos por el crédito de prueba, frente a unos 313 USD al mes en AWS; Oracle no tuvo capacidad A1 |
| Acceso a la VM | Túnel de IAP en Google Cloud (OCI Bastion en Oracle), sin puerto 22 público | SSH directo | Sin superficie SSH expuesta a internet |
| Correo | Mailtrap por outbox; las plantillas no traen píxel de rastreo, pero el *open tracking* de la cuenta sigue activo ([Correos](correos.md#privacidad)) | SMTP propio | Plan gratis con dominio verificado (DKIM y DMARC); entrega al menos una vez |
| TLS | Intercambio híbrido X25519MLKEM768 | Solo X25519 | Tráfico grabado hoy no se descifra con un computador cuántico |
| Observabilidad | Grafana Alloy hacia Grafana Cloud | Prometheus, Jaeger y Grafana en la VM | Ahorra unos 1,6 GB de RAM en la VM y entra en el plan gratis |
| Publicación | GitHub con Actions, Pages y GHCR, licencia GPL-2.0-or-later | GitLab | CI, Pages y registro gratis en repos públicos; or-later permite convivir con dependencias Apache-2.0 |

## Para seguir

Cada cifra tiene su página con el método y los datos crudos: [Pruebas](pruebas/index.md), [Corpus real](corpus.md), [Carga](carga.md), [Robustez](robustez.md) y [Seguridad](seguridad.md).

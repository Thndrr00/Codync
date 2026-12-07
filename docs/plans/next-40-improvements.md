# Las siguientes 40 mejoras

Estado: **propuestas**, 2026-12-07. Sigue a [las próximas 60 mejoras](next-59-improvements.md),
ya integradas o en curso. Las 50 originales están en [next-50-proposals.md](next-50-proposals.md).

Mismas reglas: host como fuente de verdad, paridad entre desktop (macOS/Linux/Windows), iPhone,
Android y TUI, reutilizar lo existente, tests escritos, docs y notas de phone, sin compilar.

## A. Confianza y observabilidad (1-5)

61. Panel de salud del host: latencia por método, errores por familia, colas y trabajos atascados, con
    umbral y enlace a los logs.
62. Trazas por turno enlazadas desde el outline y el comparador de ejecuciones, con export a JSON.
63. Registro de decisiones del bot: qué aprobó, por qué y bajo qué regla, con búsqueda.
64. Alertas locales configurables (error repetido, rutina fallida N veces, disco bajo) con acciones.
65. Diagnóstico "por qué no arrancó": cadena de comprobaciones del agente, backend y credenciales.

## B. Productividad del chat (6-10)

66. Comandos con argumentos y autocompletado en `/`, reutilizando el compositor y las respuestas.
67. Adjuntos por arrastrar y soltar con vista previa y límites claros en los cuatro clientes.
68. Respuestas en hilo secundario con notificación agregada al cerrar.
69. Historial de versiones de un mensaje editado, con diff y restauración.
70. Plantillas de prompt por proyecto, con variables y validación antes de enviar.

## C. Equipos (11-15)

71. Reuniones de agentes: varios bots aportan a un mismo documento con turnos y resumen final.
72. Acuerdos y decisiones del equipo con vencimiento y recordatorio.
73. Informe semanal del equipo: trabajo hecho, bloqueos, gasto y próximos pasos.
74. Detección de trabajo duplicado entre bots con propuesta de fusión.
75. Traspaso de propiedad de un bot entre dispositivos con auditoría.

## D. Rutinas y automatización (16-20)

76. Condiciones de disparo por evento (nuevo artifact, aprobación, mensaje con etiqueta).
77. Reintento con corrección: si una rutina falla por configuración, ofrecer arreglarla y reintentar.
78. Calendario de capacidad con reserva de franjas por bot y proveedor.
79. Dependencias entre rutinas visualizadas y editables en el editor de flujos.
80. Presupuesto por rutina con corte y aviso previos al límite.

## E. Memoria y conocimiento (21-25)

81. Revisión de memoria: propuestas de olvido o fusión con justificación y aprobación.
82. Citas en línea desde knowledge packs al pasar el ratón o en el detalle del mensaje.
83. Comparación de respuestas con y sin memoria para medir el valor del contexto.
84. Exportar e importar memoria por bot con resolución de conflictos.
85. Recordatorios de conocimiento obsoleto con fecha de última verificación.

## F. Diseño y contenido (26-30)

86. Comentarios anclados con hilos y mención de bots en la sala de revisión.
87. Biblioteca de componentes del brand kit, con tokens y estados.
88. Comparador visual de dos versiones de un artifact con superposición y diferencia.
89. Generación de variantes A/B de una página con métricas de elección.
90. Checklist de marca automática antes de aprobar un artifact.

## G. Plataforma y desarrolladores (31-35)

91. SDK Python y CLI `codync` con los mismos métodos que el JS.
92. Servidor MCP expuesto por el host para que otros agentes usen bots y artifacts.
93. Sandbox de plugins con límites de recursos y auditoría de accesos.
94. Versionado de la API con `minHost` por método y aviso de deprecación.
95. Página de estado del host con métricas públicas opcionales y sin datos sensibles.

## H. Calidad y release (36-40)

96. Matriz de pruebas por plataforma en CI con artefactos de resultados.
97. Pruebas de contrato entre clientes y host generadas desde `METHODS`.
98. Presupuesto de rendimiento: arranque, lista de bots, búsqueda y consumo de memoria.
99. Revisión de privacidad por cambio: qué campos nuevos salen del computador.
100. Guía de migración entre versiones mayores con pasos y verificación.

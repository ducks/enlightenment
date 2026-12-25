# Observation notes

Ask for presence or “Is the light on?” to query room/presence or light/drawn. These latest values may be retained. Their age is unknown. A ring claim reported shown means the firmware reported displaying this claim at that moment. It does not guarantee persistence, room brightness or a usable work surface. White is a preset, not a Kelvin reading.

Optional physical comparison requires a controlled scene, consent and AUTONOMOUS_CAMERA_ENABLED=true. The adapter consumes only the existing eyes/light scalar. It never opens a camera, saves a frame or forwards an image. It requires fresh permitted voice/privacy updates before and after each sample and skips the first possibly retained sample. If the publisher or permission is missing, the comparison is absent. Nothing opens the camera on the operator's behalf. Leave this disabled unless the device owner has authorized visual observation.

The bridge samples once before a request and again only after shown. A difference of at least five rounded luma levels on the 0–255 scale earns a tentative change record. This heuristic has only fixture coverage. Auto-exposure, gain, scene movement, other light and short claim duration confound it. No inference of causality, lux or a particular illuminated object is made. No raw microphone or video stream enters the application.

// Lomira (P7b): pantallas principales del técnico y del agente.
//
// Solo presentación. No usa `bind`: recibe los datos y las acciones, así que los tests la
// dibujan sin la parte de Rust (test/lomira_home_test.dart).

import 'dart:async';

import 'package:flutter/material.dart';

import '../../common.dart';
import '../../consts.dart';

typedef Translate = String Function(String);

enum LomiraStatus { ready, connecting, offline, stopped }

const double kLomiraAgentWidth = 340;
const double _kSidebarWidth = 232;

class _Tones {
  final Color card, border, text, muted;
  const _Tones(this.card, this.border, this.text, this.muted);

  static _Tones of(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark ? dark : light;

  static const light = _Tones(
      Colors.white, MyTheme.line, MyTheme.navy, MyTheme.slate);
  static const dark = _Tones(MyTheme.navySurface, MyTheme.lineDark,
      Colors.white, MyTheme.slateLight);
}

ButtonStyle _primaryButton() => ElevatedButton.styleFrom(
      backgroundColor: MyTheme.cyan,
      foregroundColor: MyTheme.navy,
      elevation: 0,
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 16),
      textStyle: const TextStyle(
          fontFamily: MyTheme.fontText,
          fontSize: 14,
          fontWeight: FontWeight.w500),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
    );

/// Símbolo y nombre, sobre azul marino.
class _Brand extends StatelessWidget {
  final String appName;
  const _Brand(this.appName);

  @override
  Widget build(BuildContext context) => Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          loadIcon(28),
          const SizedBox(width: 10),
          Text(appName,
              style: const TextStyle(
                  color: Colors.white,
                  fontSize: 18,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.2)),
        ],
      );
}

/// Origen y código fuente: la AGPL-3.0 obliga a ofrecerlos. No se puede ocultar.
class LomiraLegal extends StatelessWidget {
  final Translate tr;
  final Color color;
  final void Function(String url) onOpen;
  const LomiraLegal(
      {Key? key, required this.tr, required this.color, required this.onOpen})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final style = TextStyle(color: color, fontSize: 11, height: 1.5);
    Widget link(String text, String url) => InkWell(
        onTap: () => onOpen(url),
        child: Text(text,
            style: style.copyWith(
                decoration: TextDecoration.underline,
                decorationColor: color.withOpacity(0.5))));
    return Wrap(
      children: [
        // «RustDesk» fuera de la traducción, que lo sustituiría por Lomira.
        link('${tr('Based on')} RustDesk', 'https://rustdesk.com'),
        Text('  ·  ', style: style),
        link('${tr('Source code')} (AGPL-3.0)', kSourceCodeUrl),
      ],
    );
  }
}

/// Aviso con una acción: instalar, permisos, errores.
class LomiraNotice extends StatelessWidget {
  final String title, content, button;
  final VoidCallback onPressed;
  final String? help;
  final VoidCallback? onHelp, onClose;

  /// Dentro de la barra lateral, que ya es azul marino.
  final bool onNavy;

  const LomiraNotice(
      {Key? key,
      this.title = '',
      this.content = '',
      this.button = '',
      required this.onPressed,
      this.help,
      this.onHelp,
      this.onClose,
      this.onNavy = false})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final raised = onNavy || Theme.of(context).brightness == Brightness.dark;
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: raised ? MyTheme.navySurface : MyTheme.navy,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: MyTheme.lineDark),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (title.isNotEmpty || onClose != null)
            Row(children: [
              Expanded(
                  child: Text(title,
                      style: const TextStyle(
                          color: Colors.white,
                          fontSize: 14,
                          fontWeight: FontWeight.w700))),
              if (onClose != null)
                InkWell(
                    onTap: onClose,
                    child: const Icon(Icons.close,
                        color: MyTheme.slateLight, size: 18)),
            ]),
          if (title.isNotEmpty && content.isNotEmpty) const SizedBox(height: 6),
          if (content.isNotEmpty)
            Text(content,
                style: const TextStyle(
                    color: MyTheme.lineLight, fontSize: 13, height: 1.5)),
          if (button.isNotEmpty) ...[
            const SizedBox(height: 14),
            ElevatedButton(
                style: _primaryButton(),
                onPressed: onPressed,
                child: Text(button, textAlign: TextAlign.center)),
          ],
          if (help != null) ...[
            const SizedBox(height: 10),
            Center(
              child: InkWell(
                  onTap: onHelp,
                  child: Text(help!,
                      style: const TextStyle(
                          color: MyTheme.slateLight,
                          fontSize: 12,
                          decoration: TextDecoration.underline))),
            ),
          ],
        ],
      ),
    );
  }
}

/// Punto de color y texto corto.
class LomiraStatusLine extends StatelessWidget {
  final LomiraStatus status;
  final Translate tr;
  final VoidCallback? onStart;
  const LomiraStatusLine(
      {Key? key, required this.status, required this.tr, this.onStart})
      : super(key: key);

  static const _colors = {
    LomiraStatus.ready: Color(0xFF10B981),
    LomiraStatus.connecting: Color(0xFFF59E0B),
    LomiraStatus.offline: Color(0xFFEF4444),
    LomiraStatus.stopped: Color(0xFFEF4444),
  };
  static const _texts = {
    LomiraStatus.ready: 'Computer online',
    LomiraStatus.connecting: 'Connecting to the server',
    LomiraStatus.offline: 'No connection to the server',
    LomiraStatus.stopped: 'Service is not running',
  };

  @override
  Widget build(BuildContext context) {
    final color = _colors[status]!;
    return Row(
      children: [
        Container(
          width: 16,
          height: 16,
          alignment: Alignment.center,
          decoration: BoxDecoration(
              color: color.withOpacity(0.18), shape: BoxShape.circle),
          child: Container(
              width: 8,
              height: 8,
              decoration: BoxDecoration(color: color, shape: BoxShape.circle)),
        ),
        const SizedBox(width: 8),
        Expanded(
          child: Text(tr(_texts[status]!),
              style: TextStyle(
                  color: _Tones.of(context).text,
                  fontSize: 13,
                  fontWeight: FontWeight.w500)),
        ),
        if (status == LomiraStatus.stopped && onStart != null)
          TextButton(
              onPressed: onStart,
              child: Text(tr('Start service'),
                  style: TextStyle(
                      fontSize: 13,
                      color: Theme.of(context).colorScheme.secondary))),
      ],
    );
  }
}

/// Técnico: barra lateral y una tarjeta de estado. Las sesiones se abren desde la consola.
class LomiraTechnicianHome extends StatelessWidget {
  final String appName;
  final Translate tr;

  /// Windows solo abre los enlaces lomira:// si el programa está instalado.
  final bool canOpenLinks;
  final VoidCallback? onInstall, onSettings;
  final void Function(String url) onOpen;
  final Widget? notices;

  const LomiraTechnicianHome(
      {Key? key,
      required this.appName,
      required this.tr,
      required this.canOpenLinks,
      required this.onOpen,
      this.onInstall,
      this.onSettings,
      this.notices})
      : super(key: key);

  @override
  Widget build(BuildContext context) => Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _sidebar(),
          Expanded(
            child: ColoredBox(
              color: Theme.of(context).scaffoldBackgroundColor,
              child: Center(
                  child: SingleChildScrollView(
                      padding: const EdgeInsets.all(24),
                      child: _card(context))),
            ),
          ),
        ],
      );

  Widget _sidebar() => Container(
        width: _kSidebarWidth,
        decoration: const BoxDecoration(
            color: MyTheme.navy,
            border: Border(right: BorderSide(color: MyTheme.navySurface))),
        padding: const EdgeInsets.fromLTRB(16, 20, 16, 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _Brand(appName),
            const SizedBox(height: 24),
            Expanded(
                child: SingleChildScrollView(
                    child: notices ?? const SizedBox.shrink())),
            if (onSettings != null)
              // Material propio: sin él, el resalte quedaría detrás del fondo.
              Material(
                color: Colors.transparent,
                child: InkWell(
                  onTap: onSettings,
                  borderRadius: BorderRadius.circular(8),
                  hoverColor: MyTheme.navySurface,
                  child: Padding(
                    padding: const EdgeInsets.all(8),
                    child: Row(children: [
                      const Icon(Icons.settings_outlined,
                          color: MyTheme.lineLight, size: 18),
                      const SizedBox(width: 10),
                      Expanded(
                          child: Text(tr('Settings'),
                              style: const TextStyle(
                                  color: MyTheme.lineLight, fontSize: 13))),
                    ]),
                  ),
                ),
              ),
            const Divider(color: MyTheme.lineDark, height: 24),
            LomiraLegal(tr: tr, color: MyTheme.slateLight, onOpen: onOpen),
          ],
        ),
      );

  Widget _card(BuildContext context) {
    final tones = _Tones.of(context);
    return Container(
      constraints: const BoxConstraints(maxWidth: 440),
      padding: const EdgeInsets.symmetric(horizontal: 32, vertical: 40),
      decoration: BoxDecoration(
        color: tones.card,
        borderRadius: BorderRadius.circular(16),
        border: Border.all(color: tones.border),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          loadIcon(72),
          const SizedBox(height: 24),
          Text(
              tr(canOpenLinks
                  ? 'Ready to receive sessions'
                  : 'Install Lomira to receive sessions'),
              textAlign: TextAlign.center,
              style: TextStyle(
                  color: tones.text,
                  fontSize: 20,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.3)),
          const SizedBox(height: 10),
          Text(
              tr(canOpenLinks
                  ? 'Press Connect in the Lomira console and the session will open here.'
                  : 'Windows only opens links from the console once Lomira is installed.'),
              textAlign: TextAlign.center,
              style: TextStyle(color: tones.muted, fontSize: 14, height: 1.5)),
          if (!canOpenLinks && onInstall != null) ...[
            const SizedBox(height: 24),
            ElevatedButton(
                style: _primaryButton(),
                onPressed: onInstall,
                child: Text(tr('Install'))),
          ],
        ],
      ),
    );
  }
}

/// Agente: el ID del equipo, su estado y poco más. La ventana se ajusta a este contenido.
class LomiraAgentHome extends StatelessWidget {
  final String appName;
  final Translate tr;
  final TextEditingController id;
  final void Function(String id) onCopy;
  final VoidCallback onSettings;
  final void Function(String url) onOpen;
  final Widget status;

  /// Alertas de seguridad de RustDesk: van siempre arriba.
  final Widget? warning;
  final Widget? password, notices;

  const LomiraAgentHome(
      {Key? key,
      required this.appName,
      required this.tr,
      required this.id,
      required this.onCopy,
      required this.onSettings,
      required this.onOpen,
      required this.status,
      this.warning,
      this.password,
      this.notices})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final tones = _Tones.of(context);
    return SizedBox(
      width: kLomiraAgentWidth,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (warning != null) warning!,
          Material(
            color: MyTheme.navy,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 14, 10, 14),
              child: Row(children: [
                Expanded(child: _Brand(appName)),
                IconButton(
                    tooltip: tr('Settings'),
                    onPressed: onSettings,
                    icon: const Icon(Icons.settings_outlined,
                        color: MyTheme.lineLight, size: 20)),
              ]),
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                LomiraIdCard(id: id, tr: tr, onCopy: onCopy),
                if (password != null) password!,
                const SizedBox(height: 16),
                status,
                if (notices != null) notices!,
                const SizedBox(height: 20),
                LomiraLegal(tr: tr, color: tones.muted, onOpen: onOpen),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class LomiraIdCard extends StatefulWidget {
  final TextEditingController id;
  final Translate tr;
  final void Function(String id) onCopy;
  const LomiraIdCard(
      {Key? key, required this.id, required this.tr, required this.onCopy})
      : super(key: key);

  @override
  State<LomiraIdCard> createState() => _LomiraIdCardState();
}

class _LomiraIdCardState extends State<LomiraIdCard> {
  Timer? _reset;

  @override
  void dispose() {
    _reset?.cancel();
    super.dispose();
  }

  void _copy(String text) {
    widget.onCopy(text);
    _reset?.cancel();
    setState(() {
      _reset = Timer(const Duration(seconds: 2), () {
        setState(() => _reset = null);
      });
    });
  }

  @override
  Widget build(BuildContext context) {
    final tones = _Tones.of(context);
    final tr = widget.tr;
    final accent = Theme.of(context).colorScheme.secondary;
    return Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: tones.card,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: tones.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Container(height: 3, color: MyTheme.cyan),
          Padding(
            padding: const EdgeInsets.fromLTRB(18, 16, 18, 12),
            child: ValueListenableBuilder<TextEditingValue>(
              valueListenable: widget.id,
              builder: (context, value, _) {
                final id = value.text;
                final assigned =
                    id.isNotEmpty && id != tr('Generating ...');
                return Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(tr('ID of this computer'),
                        style: TextStyle(
                            color: tones.muted,
                            fontSize: 12,
                            fontWeight: FontWeight.w500)),
                    const SizedBox(height: 8),
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      alignment: Alignment.centerLeft,
                      child: Text(id,
                          maxLines: 1,
                          style: TextStyle(
                              color: tones.text,
                              fontFamily: MyTheme.fontCode,
                              fontSize: 30,
                              fontWeight: FontWeight.w700)),
                    ),
                    const SizedBox(height: 6),
                    Text(tr('Your technician may ask you for it.'),
                        style: TextStyle(color: tones.muted, fontSize: 12)),
                    const SizedBox(height: 10),
                    OutlinedButton.icon(
                      style: OutlinedButton.styleFrom(
                        foregroundColor: accent,
                        backgroundColor: Colors.transparent,
                        side: BorderSide(color: accent),
                        padding: const EdgeInsets.symmetric(
                            horizontal: 14, vertical: 12),
                      ),
                      onPressed: assigned ? () => _copy(id) : null,
                      icon: Icon(_reset == null ? Icons.copy : Icons.check,
                          size: 16),
                      label: Text(tr(_reset == null ? 'Copy ID' : 'Copied'),
                          style: const TextStyle(fontSize: 13)),
                    ),
                  ],
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

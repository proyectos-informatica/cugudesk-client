import 'dart:convert';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart' show MyTheme;
import 'package:flutter_hbb/common/widgets/lomira_home.dart';
import 'package:flutter_hbb/consts.dart' show kSourceCodeUrl;
import 'package:flutter_test/flutter_test.dart';

/// Los textos en español salen de src/lang/es.rs: así el test falla si falta alguno.
final Map<String, String> _es = {
  for (final m in RegExp(r'^\s*\("((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)"\),', multiLine: true)
      .allMatches(File('../src/lang/es.rs').readAsStringSync()))
    m[1]!: m[2]!
};
String tr(String key) =>
    _es[key] ?? (throw TestFailure('Falta traducir: $key'));

const _screen = Key('pantalla');

Future<void> _loadFonts() async {
  final manifest =
      jsonDecode(await rootBundle.loadString('FontManifest.json')) as List;
  for (final family in manifest) {
    final loader = FontLoader(family['family'] as String);
    for (final font in family['fonts'] as List) {
      loader.addFont(rootBundle.load(font['asset'] as String));
    }
    await loader.load();
  }
}

Future<void> _show(WidgetTester tester, Widget child,
    {ThemeData? theme, Size size = const Size(900, 600)}) async {
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = size;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(MaterialApp(
    debugShowCheckedModeBanner: false,
    theme: theme ?? MyTheme.lightTheme,
    home: RepaintBoundary(key: _screen, child: Scaffold(body: child)),
  ));
  // El símbolo es un SVG y se carga fuera del reloj simulado.
  for (var i = 0; i < 3; i++) {
    await tester
        .runAsync(() => Future.delayed(const Duration(milliseconds: 50)));
    await tester.pump();
  }
}

/// Imagen de la pantalla, para revisarla sin compilar el programa. El CI la publica.
/// Antes de pulsar nada: con una animación a medias, Flutter no deja capturar.
Future<void> _capture(WidgetTester tester, String name) async {
  final boundary =
      tester.renderObject<RenderRepaintBoundary>(find.byKey(_screen));
  await tester.runAsync(() async {
    final image = await boundary.toImage(pixelRatio: 2);
    final png = await image.toByteData(format: ui.ImageByteFormat.png);
    final file = File('build/lomira/$name.png');
    await file.create(recursive: true);
    await file.writeAsBytes(png!.buffer.asUint8List());
  });
}

Widget _technician(
        {bool installed = true,
        VoidCallback? onInstall,
        void Function(String)? onOpen,
        Widget? notices}) =>
    LomiraTechnicianHome(
      appName: 'Lomira',
      tr: tr,
      canOpenLinks: installed,
      onInstall: onInstall ?? () {},
      onSettings: () {},
      onOpen: onOpen ?? (_) {},
      notices: notices,
    );

Widget _agent(TextEditingController id,
        {LomiraStatus status = LomiraStatus.ready,
        void Function(String)? onCopy,
        void Function(String)? onOpen,
        Widget? notices}) =>
    Align(
      alignment: Alignment.topLeft,
      child: LomiraAgentHome(
        appName: 'Lomira',
        tr: tr,
        id: id,
        onCopy: onCopy ?? (_) {},
        onSettings: () {},
        onOpen: onOpen ?? (_) {},
        status: LomiraStatusLine(status: status, tr: tr, onStart: () {}),
        notices: notices,
      ),
    );

Widget _installNotice(VoidCallback onPressed) => LomiraNotice(
        content: tr('lomira_install_tip'),
        button: tr('Install'),
        onPressed: onPressed)
    .paddingTop(20);

extension on Widget {
  Widget paddingTop(double value) =>
      Padding(padding: EdgeInsets.only(top: value), child: this);
}

void main() {
  setUpAll(_loadFonts);

  for (final entry
      in {'claro': MyTheme.lightTheme, 'oscuro': MyTheme.darkTheme}.entries) {
    final theme = entry.value;

    testWidgets('técnico, tema ${entry.key}', (tester) async {
      await _show(tester, _technician(), theme: theme);
      expect(find.text('Listo para recibir sesiones'), findsOneWidget);
      expect(find.text('Instalar'), findsNothing);
      // Las conexiones a mano están bloqueadas (P4): no se ofrecen.
      expect(find.byType(EditableText), findsNothing);
      await _capture(tester, 'tecnico-${entry.key}');
    });

    testWidgets('técnico sin instalar, tema ${entry.key}', (tester) async {
      var installs = 0;
      await _show(tester,
          _technician(installed: false, onInstall: () => installs++),
          theme: theme);
      // Sin instalar, Windows no abre los enlaces: no puede decir que está listo.
      expect(find.text('Listo para recibir sesiones'), findsNothing);
      await _capture(tester, 'tecnico-sin-instalar-${entry.key}');
      await tester.tap(find.text('Instalar'));
      expect(installs, 1);
    });

    testWidgets('agente, tema ${entry.key}', (tester) async {
      final id = TextEditingController(text: '123 456 789');
      addTearDown(id.dispose);
      var installs = 0;
      await _show(tester, _agent(id, notices: _installNotice(() => installs++)),
          theme: theme, size: const Size(kLomiraAgentWidth, 600));
      final text = tester.widget<Text>(find.text('123 456 789'));
      expect(text.style!.fontFamily, MyTheme.fontCode);
      expect(find.text('Equipo en línea'), findsOneWidget);
      await _capture(tester, 'agente-${entry.key}');
      await tester.tap(find.text('Instalar'));
      expect(installs, 1);
    });
  }

  testWidgets('copiar el ID lo confirma y vuelve a su estado', (tester) async {
    final id = TextEditingController(text: tr('Generating ...'));
    addTearDown(id.dispose);
    final copied = <String>[];
    await _show(tester, _agent(id, onCopy: copied.add),
        size: const Size(kLomiraAgentWidth, 600));
    // Mientras no hay ID, no se copia el texto provisional.
    await tester.tap(find.text('Copiar ID'));
    expect(copied, isEmpty);

    id.text = '123 456 789';
    await tester.pump();
    await tester.tap(find.text('Copiar ID'));
    await tester.pump();
    expect(copied, ['123 456 789']);
    expect(find.text('Copiado'), findsOneWidget);
    await tester.pump(const Duration(seconds: 3));
    expect(find.text('Copiar ID'), findsOneWidget);
  });

  testWidgets('cada estado tiene su texto y solo el parado se puede iniciar',
      (tester) async {
    for (final status in LomiraStatus.values) {
      final id = TextEditingController(text: '123 456 789');
      await _show(tester, _agent(id, status: status),
          size: const Size(kLomiraAgentWidth, 600));
      expect(find.text('Equipo en línea'),
          status == LomiraStatus.ready ? findsOneWidget : findsNothing);
      expect(find.text('Iniciar Servicio'),
          status == LomiraStatus.stopped ? findsOneWidget : findsNothing);
      await tester.pumpWidget(const SizedBox());
      id.dispose();
    }
  });

  testWidgets('las dos pantallas enlazan a RustDesk y al código fuente',
      (tester) async {
    final id = TextEditingController(text: '123 456 789');
    addTearDown(id.dispose);
    for (final screen in [
      (void Function(String) open) => _technician(onOpen: open),
      (void Function(String) open) => _agent(id, onOpen: open),
    ]) {
      final opened = <String>[];
      await _show(tester, screen(opened.add));
      await tester.tap(find.text('Basado en RustDesk'));
      await tester.tap(find.text('Código fuente (AGPL-3.0)'));
      expect(opened, ['https://rustdesk.com', kSourceCodeUrl]);
    }
  });

  testWidgets('la ventana del técnico admite avisos y tamaños pequeños',
      (tester) async {
    await _show(
        tester,
        _technician(
            notices: LomiraNotice(
                title: 'Status',
                content: 'Texto largo de aviso. ' * 20,
                button: 'Actualizar',
                onPressed: () {},
                onNavy: true)),
        size: const Size(560, 360));
    expect(tester.takeException(), isNull);
  });
}

import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/models/server_model.dart';
import 'package:provider/provider.dart';
import 'package:url_launcher/url_launcher_string.dart';

class ConfigDeskHomeView extends StatelessWidget {
  const ConfigDeskHomeView({
    Key? key,
    required this.contentKey,
    required this.helpCards,
    required this.statusWidget,
    required this.onOpenSettings,
  }) : super(key: key);

  final GlobalKey contentKey;
  final Widget helpCards;
  final Widget statusWidget;
  final VoidCallback onOpenSettings;

  static const Color _accentOrange = Color(0xFFF37000);
  static const Color _darkText = Color(0xFF141414);
  static const Color _greyPillBg = Color(0xFFEAEAEA);

  Future<void> _openUrl(String url) async {
    if (await canLaunchUrlString(url)) {
      await launchUrlString(url);
    }
  }

  void _copyToClipboard(String value) {
    Clipboard.setData(ClipboardData(text: value));
    showToast(translate("Copied"));
  }

  @override
  Widget build(BuildContext context) {
    return Theme(
      data: ThemeData.light(),
      child: DefaultTextStyle(
        style: const TextStyle(
          color: _darkText,
          fontSize: 13,
          fontFamily: 'Roboto',
        ),
        child: Container(
          width: 380.0,
          color: const Color(0xFFF8F8F8),
          child: Stack(
            children: [
              Positioned.fill(
                child: CustomPaint(
                  painter: _ConfigDeskBackgroundPainter(),
                ),
              ),
              Column(
                children: [
                  Expanded(
                    child: SingleChildScrollView(
                      child: Padding(
                        key: contentKey,
                        padding: const EdgeInsets.fromLTRB(20, 10, 20, 10),
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            _buildTopBar(),
                            const SizedBox(height: 2),
                            _buildBrandHeader(),
                            const SizedBox(height: 16),
                            _buildHeroStrip(),
                            const SizedBox(height: 16),
                            _buildIdSection(),
                            helpCards,
                            const SizedBox(height: 14),
                            _buildPhonePill('795 520 520'),
                            const SizedBox(height: 10),
                            _buildPhonePill('660 017 171'),
                            const SizedBox(height: 10),
                            _buildInfoPill(
                              icon: Icons.mail_outline_rounded,
                              text: 'biuro@itcr.pl',
                              onTap: () => _openUrl('mailto:biuro@itcr.pl'),
                            ),
                            const SizedBox(height: 8),
                            _buildInfoPill(
                              icon: Icons.language_rounded,
                              text: 'www.itcr.pl',
                              onTap: () => _openUrl('https://www.itcr.pl'),
                            ),
                            const SizedBox(height: 14),
                            _buildConsentFooter(),
                            const SizedBox(height: 10),
                            _buildStatusStrip(),
                          ],
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildTopBar() {
    return Row(
      mainAxisAlignment: MainAxisAlignment.end,
      children: [
        Material(
          color: Colors.transparent,
          child: InkWell(
            onTap: onOpenSettings,
            borderRadius: BorderRadius.circular(14),
            child: Tooltip(
              message: translate('Settings'),
              child: const Padding(
                padding: EdgeInsets.all(4),
                child: Icon(
                  Icons.settings_outlined,
                  size: 18,
                  color: Color(0xFF777777),
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildBrandHeader() {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 158,
          height: 74,
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(16),
            border: Border.all(color: _darkText, width: 3.5),
            color: Colors.white,
          ),
          child: ClipRRect(
            borderRadius: BorderRadius.circular(12.5),
            child: Row(
              children: [
                const Expanded(
                  child: ColoredBox(
                    color: Colors.white,
                    child: Center(
                      child: Text(
                        'IT',
                        style: TextStyle(
                          fontSize: 44,
                          fontWeight: FontWeight.w900,
                          color: _darkText,
                          height: 1.0,
                          letterSpacing: -1.5,
                        ),
                      ),
                    ),
                  ),
                ),
                Expanded(
                  child: ColoredBox(
                    color: const Color(0xFFFF7A00),
                    child: Center(
                      child: CustomPaint(
                        size: const Size(44, 44),
                        painter: _PowerSymbolPainter(),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 7),
        const Text(
          'IT CONFIG',
          style: TextStyle(
            fontSize: 15,
            fontWeight: FontWeight.w600,
            letterSpacing: 6.0,
            color: Color(0xFF1F1F1F),
          ),
        ),
        const SizedBox(height: 6),
        Row(
          children: [
            Expanded(
              child: Container(
                height: 2,
                color: _accentOrange,
              ),
            ),
            const Padding(
              padding: EdgeInsets.symmetric(horizontal: 10),
              child: Text(
                'Cezary Rzymski',
                style: TextStyle(
                  fontSize: 21,
                  fontWeight: FontWeight.w800,
                  color: _darkText,
                ),
              ),
            ),
            Expanded(
              child: Container(
                height: 2,
                color: _accentOrange,
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildHeroStrip() {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        CustomPaint(
          size: const Size(74, 52),
          painter: _LaptopSupportPainter(),
        ),
        const SizedBox(width: 10),
        Container(
          width: 2,
          height: 62,
          color: _accentOrange,
        ),
        const SizedBox(width: 10),
        const Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                'Pomoc zdalna –',
                style: TextStyle(
                  fontSize: 15.5,
                  fontWeight: FontWeight.w800,
                  color: _darkText,
                  height: 1.25,
                ),
              ),
              Text(
                'szybko, wygodnie',
                style: TextStyle(
                  fontSize: 15.5,
                  fontWeight: FontWeight.w800,
                  color: Color(0xFFD85A00),
                  height: 1.25,
                ),
              ),
              Text(
                'i bezpiecznie!',
                style: TextStyle(
                  fontSize: 15.5,
                  fontWeight: FontWeight.w800,
                  color: Color(0xFFD85A00),
                  height: 1.25,
                ),
              ),
            ],
          ),
        ),
        const SizedBox(width: 8),
        CustomPaint(
          size: const Size(44, 52),
          painter: _ShieldLockPainter(),
        ),
      ],
    );
  }

  Widget _buildIdSection() {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        const Text(
          'Twoje ID:',
          textAlign: TextAlign.center,
          style: TextStyle(
            fontSize: 18,
            fontWeight: FontWeight.w800,
            color: _darkText,
          ),
        ),
        const SizedBox(height: 6),
        Consumer<ServerModel>(
          builder: (context, model, _) {
            final rawId = model.serverId.text.trim();
            final hasId = rawId.isNotEmpty;
            return Material(
              color: Colors.white,
              borderRadius: BorderRadius.circular(16),
              child: InkWell(
                borderRadius: BorderRadius.circular(16),
                onTap: hasId ? () => _copyToClipboard(rawId) : null,
                child: Container(
                  height: 50,
                  padding: const EdgeInsets.symmetric(horizontal: 14),
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: _accentOrange, width: 2.5),
                  ),
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      Center(
                        child: Text(
                          hasId ? rawId : translate('Generating ...'),
                          style: TextStyle(
                            fontSize: hasId ? 24 : 15,
                            fontWeight: FontWeight.w800,
                            letterSpacing: hasId ? 1.5 : 0.2,
                            color: hasId ? _darkText : const Color(0xFF777777),
                          ),
                        ),
                      ),
                      if (hasId)
                        Positioned(
                          right: 0,
                          child: Tooltip(
                            message: translate('Copy'),
                            child: const Icon(
                              Icons.copy_rounded,
                              size: 18,
                              color: _accentOrange,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              ),
            );
          },
        ),
      ],
    );
  }

  Widget _buildPhonePill(String phone) {
    return Material(
      color: Colors.transparent,
      borderRadius: BorderRadius.circular(24),
      child: InkWell(
        borderRadius: BorderRadius.circular(24),
        onTap: () => _copyToClipboard(phone),
        child: Ink(
          height: 44,
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(24),
            gradient: const LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [
                Color(0xFFFF8C00),
                Color(0xFFDF5600),
              ],
            ),
            boxShadow: const [
              BoxShadow(
                color: Color(0x26000000),
                blurRadius: 4,
                offset: Offset(0, 2),
              ),
            ],
          ),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 18),
            child: Row(
              children: [
                const SizedBox(
                  width: 30,
                  child: Icon(Icons.phone, color: Colors.white, size: 24),
                ),
                Container(
                  width: 1.5,
                  height: 26,
                  margin: const EdgeInsets.symmetric(horizontal: 12),
                  color: Colors.white.withOpacity(0.85),
                ),
                Expanded(
                  child: Text(
                    phone,
                    style: const TextStyle(
                      fontSize: 22,
                      fontWeight: FontWeight.w800,
                      color: Colors.white,
                      letterSpacing: 1.0,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildInfoPill({
    required IconData icon,
    required String text,
    required VoidCallback onTap,
  }) {
    return Material(
      color: _greyPillBg,
      borderRadius: BorderRadius.circular(20),
      child: InkWell(
        borderRadius: BorderRadius.circular(20),
        onTap: onTap,
        child: Container(
          height: 36,
          padding: const EdgeInsets.symmetric(horizontal: 18),
          child: Row(
            children: [
              SizedBox(
                width: 30,
                child: Icon(icon, color: _accentOrange, size: 22),
              ),
              Container(
                width: 1.5,
                height: 20,
                margin: const EdgeInsets.symmetric(horizontal: 12),
                color: _accentOrange,
              ),
              Expanded(
                child: Text(
                  text,
                  style: const TextStyle(
                    fontSize: 17,
                    fontWeight: FontWeight.w700,
                    color: _darkText,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildConsentFooter() {
    return Row(
      children: [
        SizedBox(
          width: 32,
          child: Container(height: 1.5, color: _accentOrange),
        ),
        const SizedBox(width: 8),
        const Icon(Icons.lock_rounded, size: 18, color: _darkText),
        const SizedBox(width: 8),
        const Expanded(
          child: Text(
            'Połączenie zdalne realizowane\nwyłącznie za Twoją zgodą.',
            textAlign: TextAlign.center,
            style: TextStyle(
              fontSize: 11.5,
              fontStyle: FontStyle.italic,
              fontWeight: FontWeight.w500,
              color: Color(0xFF222222),
              height: 1.25,
            ),
          ),
        ),
        const SizedBox(width: 8),
        SizedBox(
          width: 32,
          child: Container(height: 1.5, color: _accentOrange),
        ),
      ],
    );
  }

  Widget _buildStatusStrip() {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
      decoration: BoxDecoration(
        color: Colors.white.withOpacity(0.85),
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: const Color(0xFFE0E0E0)),
      ),
      child: statusWidget,
    );
  }
}

class _ConfigDeskBackgroundPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;

    final basePaint = Paint()..color = const Color(0xFFF8F8F8);
    canvas.drawRect(Offset.zero & size, basePaint);

    // Subtle diagonal light-grey decorative bands
    final wavePaint = Paint()..color = const Color(0xFFEFEFEF);
    final wave1 = Path()
      ..moveTo(0, h * 0.16)
      ..quadraticBezierTo(w * 0.45, h * 0.04, w, h * 0.18)
      ..lineTo(w, h * 0.34)
      ..quadraticBezierTo(w * 0.48, h * 0.20, 0, h * 0.32)
      ..close();
    canvas.drawPath(wave1, wavePaint);

    final wave2 = Path()
      ..moveTo(0, h * 0.68)
      ..quadraticBezierTo(w * 0.55, h * 0.56, w, h * 0.72)
      ..lineTo(w, h * 0.86)
      ..quadraticBezierTo(w * 0.50, h * 0.72, 0, h * 0.84)
      ..close();
    canvas.drawPath(wave2, wavePaint);

    // Top-left orange corner ribbons
    final topRibbonOuter = Path()
      ..moveTo(0, 0)
      ..lineTo(w * 0.38, 0)
      ..quadraticBezierTo(w * 0.22, h * 0.09, 0, h * 0.15)
      ..close();
    canvas.drawPath(
      topRibbonOuter,
      Paint()
        ..shader = const LinearGradient(
          colors: [Color(0xFFFF9B00), Color(0xFFE65C00)],
        ).createShader(Rect.fromLTWH(0, 0, w * 0.4, h * 0.16)),
    );

    final topRibbonInner = Path()
      ..moveTo(0, 0)
      ..lineTo(w * 0.23, 0)
      ..quadraticBezierTo(w * 0.12, h * 0.06, 0, h * 0.09)
      ..close();
    canvas.drawPath(topRibbonInner, Paint()..color = const Color(0xFFFFB224));

    // Bottom-right orange corner ribbons
    final bottomRibbonOuter = Path()
      ..moveTo(w, h)
      ..lineTo(w * 0.55, h)
      ..quadraticBezierTo(w * 0.78, h * 0.90, w, h * 0.83)
      ..close();
    canvas.drawPath(
      bottomRibbonOuter,
      Paint()
        ..shader = const LinearGradient(
          colors: [Color(0xFFE65C00), Color(0xFFFF9800)],
        ).createShader(Rect.fromLTWH(w * 0.5, h * 0.8, w * 0.5, h * 0.2)),
    );

    final bottomRibbonInner = Path()
      ..moveTo(w, h)
      ..lineTo(w * 0.72, h)
      ..quadraticBezierTo(w * 0.88, h * 0.94, w, h * 0.89)
      ..close();
    canvas.drawPath(bottomRibbonInner, Paint()..color = const Color(0xFFFF7A00));
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

class _PowerSymbolPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2 + 1.5);
    final radius = size.width * 0.34;
    final strokePaint = Paint()
      ..color = const Color(0xFF111111)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4.5
      ..strokeCap = StrokeCap.round;

    // Arc from -50 deg to +230 deg (leaving gap at the top)
    const startAngle = -math.pi / 2 + 0.55;
    const sweepAngle = math.pi * 2 - 1.1;
    canvas.drawArc(
      Rect.fromCircle(center: center, radius: radius),
      startAngle,
      sweepAngle,
      false,
      strokePaint,
    );

    // Top vertical stem
    canvas.drawLine(
      Offset(center.dx, center.dy - radius - 2.5),
      Offset(center.dx, center.dy - 1.0),
      strokePaint,
    );
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

class _LaptopSupportPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;

    final darkPaint = Paint()..color = const Color(0xFF141414);
    final orangePaint = Paint()..color = const Color(0xFFF37000);
    final whiteStroke = Paint()
      ..color = Colors.white
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.8
      ..strokeJoin = StrokeJoin.round;

    // Laptop screen outer frame
    final frameRect = RRect.fromRectAndRadius(
      Rect.fromLTWH(w * 0.10, h * 0.06, w * 0.80, h * 0.72),
      const Radius.circular(4),
    );
    canvas.drawRRect(frameRect, darkPaint);

    // Orange inner display
    final screenRect = RRect.fromRectAndRadius(
      Rect.fromLTWH(w * 0.15, h * 0.13, w * 0.70, h * 0.58),
      const Radius.circular(2),
    );
    canvas.drawRRect(screenRect, orangePaint);

    // Two mini monitors inside screen
    canvas.drawRect(
      Rect.fromLTWH(w * 0.22, h * 0.24, w * 0.22, h * 0.20),
      whiteStroke,
    );
    canvas.drawLine(
      Offset(w * 0.33, h * 0.44),
      Offset(w * 0.33, h * 0.50),
      whiteStroke,
    );
    canvas.drawLine(
      Offset(w * 0.27, h * 0.50),
      Offset(w * 0.39, h * 0.50),
      whiteStroke,
    );

    canvas.drawRect(
      Rect.fromLTWH(w * 0.56, h * 0.36, w * 0.22, h * 0.20),
      whiteStroke,
    );
    canvas.drawLine(
      Offset(w * 0.67, h * 0.56),
      Offset(w * 0.67, h * 0.62),
      whiteStroke,
    );
    canvas.drawLine(
      Offset(w * 0.61, h * 0.62),
      Offset(w * 0.73, h * 0.62),
      whiteStroke,
    );

    // Bidirectional arrows between monitors
    canvas.drawLine(
      Offset(w * 0.47, h * 0.30),
      Offset(w * 0.59, h * 0.30),
      whiteStroke,
    );
    canvas.drawLine(
      Offset(w * 0.41, h * 0.54),
      Offset(w * 0.53, h * 0.54),
      whiteStroke,
    );

    // Laptop base
    final basePath = Path()
      ..moveTo(w * 0.02, h * 0.80)
      ..lineTo(w * 0.98, h * 0.80)
      ..lineTo(w * 0.93, h * 0.92)
      ..lineTo(w * 0.07, h * 0.92)
      ..close();
    canvas.drawPath(basePath, darkPaint);
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

class _ShieldLockPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;

    final shieldPath = Path()
      ..moveTo(w * 0.5, h * 0.04)
      ..lineTo(w * 0.94, h * 0.18)
      ..quadraticBezierTo(w * 0.92, h * 0.72, w * 0.5, h * 0.96)
      ..quadraticBezierTo(w * 0.08, h * 0.72, w * 0.06, h * 0.18)
      ..close();

    canvas.drawPath(
      shieldPath,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFFFF9800), Color(0xFFE65C00)],
        ).createShader(Offset.zero & size),
    );

    final innerShield = Path()
      ..moveTo(w * 0.5, h * 0.13)
      ..lineTo(w * 0.84, h * 0.24)
      ..quadraticBezierTo(w * 0.82, h * 0.67, w * 0.5, h * 0.87)
      ..quadraticBezierTo(w * 0.18, h * 0.67, w * 0.16, h * 0.24)
      ..close();
    canvas.drawPath(
      innerShield,
      Paint()
        ..color = Colors.white
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );

    // Padlock body
    final whiteFill = Paint()..color = Colors.white;
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        Rect.fromLTWH(w * 0.32, h * 0.45, w * 0.36, h * 0.27),
        const Radius.circular(3.5),
      ),
      whiteFill,
    );

    // Padlock shackle
    canvas.drawArc(
      Rect.fromLTWH(w * 0.37, h * 0.30, w * 0.26, h * 0.26),
      math.pi,
      math.pi,
      false,
      Paint()
        ..color = Colors.white
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3.2,
    );

    // Keyhole
    canvas.drawCircle(
      Offset(w * 0.50, h * 0.56),
      2.6,
      Paint()..color = const Color(0xFFE65C00),
    );
    canvas.drawRect(
      Rect.fromCenter(center: Offset(w * 0.50, h * 0.62), width: 2.2, height: 6.5),
      Paint()..color = const Color(0xFFE65C00),
    );
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

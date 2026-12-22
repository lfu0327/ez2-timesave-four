const _rates = {'TW': 5, 'JP': 10, 'HK': 0};

int taxOf(int cents, String country) {
  final r = _rates[country];
  if (r == null) throw ArgumentError('no tax for $country');
  return (cents * r + 50) ~/ 100;
}

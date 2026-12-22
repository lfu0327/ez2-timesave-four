int shipping(int cents, String country) {
  if (cents >= 100000) return 0;
  return country == 'TW' ? 8000 : 25000;
}

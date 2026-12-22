sealed class Load<T> {
  const Load();
}

class Loading<T> extends Load<T> {
  const Loading();
}

class Ok<T> extends Load<T> {
  const Ok(this.value);
  final T value;
}

class Failed<T> extends Load<T> {
  const Failed(this.why);
  final String why;
}

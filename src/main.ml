fn int add(int a, int b) {
    return a + b;
}

fn int double(int x) {
    return x * 2;
}

fn void main() {
    let int x = add(10, 20);

    x = double(x);

    print(x);
}

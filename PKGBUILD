pkgname=codebase
pkgver=0.1.3
pkgrel=1
pkgdesc="Concatenate a codebase into a single copy-pasteable file"
arch=('x86_64' 'aarch64')
url="https://github.com/Magyx/codebase"
license=('MIT')
depends=('gcc-libs')
makedepends=('rust' 'cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/Magyx/codebase/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('450ce1d8f30b9ae8a47b83086547461b210b04570a6434bc15aff1429eaed55a')

prepare() {
  cd "$pkgname-$pkgver"
  cargo fetch --locked
}

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --frozen --locked
}

check() {
  cd "$pkgname-$pkgver"
  cargo test --release --frozen --locked
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/codebase" "$pkgdir/usr/bin/codebase"

  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}

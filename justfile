name        := 'colpiq'
prefix      := '/usr'
bin-dir     := prefix / 'bin'
app-dir     := prefix / 'share' / 'applications'
icon-dir    := prefix / 'share' / 'icons' / 'hicolor' / 'scalable' / 'apps'
metainfo-dir:= prefix / 'share' / 'metainfo'

# Default: build both release binaries (GUI + applet).
default: build-release

build-release:
    cargo build --release --workspace

# Build, then install everything to {{prefix}} (use sudo).
install: build-release
    install -Dm0755 target/release/colpiq        {{bin-dir}}/colpiq
    install -Dm0755 target/release/colpiq-applet {{bin-dir}}/colpiq-applet
    install -Dm0644 resources/com.asapdotid.Colpiq.desktop \
                    {{app-dir}}/com.asapdotid.Colpiq.desktop
    install -Dm0644 applet/resources/com.asapdotid.ColpiqApplet.desktop \
                    {{app-dir}}/com.asapdotid.ColpiqApplet.desktop
    install -Dm0644 resources/com.asapdotid.Colpiq.svg \
                    {{icon-dir}}/com.asapdotid.Colpiq.svg
    install -Dm0644 resources/com.asapdotid.Colpiq.metainfo.xml \
                    {{metainfo-dir}}/com.asapdotid.Colpiq.metainfo.xml

uninstall:
    rm -f {{bin-dir}}/colpiq
    rm -f {{bin-dir}}/colpiq-applet
    rm -f {{app-dir}}/com.asapdotid.Colpiq.desktop
    rm -f {{app-dir}}/com.asapdotid.ColpiqApplet.desktop
    rm -f {{icon-dir}}/com.asapdotid.Colpiq.svg
    rm -f {{metainfo-dir}}/com.asapdotid.Colpiq.metainfo.xml

clean:
    cargo clean

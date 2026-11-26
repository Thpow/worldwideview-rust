# Hawaii Volcanoes

WorldWideView Rust data-source package for `arcgis.1da8d9917076.l0`.

ArcGIS FeatureServer layer 'HawaiiVolcanoes' from 'Hawaii Volcanoes'. Volcanoes on Hawaii Island

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1da8d99170764a98a590c0346be7bcc4
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/HawaiiVolcanoes/FeatureServer
- Layer: `HawaiiVolcanoes` (`esriGeometryPoint`)
- Owner: `IDM800121925_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

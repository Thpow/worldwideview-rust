# Data Centers (jkaneff NVRC)

WorldWideView Rust data-source package for `arcgis.ffda13ae2bb8.l0`.

ArcGIS FeatureServer layer 'Data_Centers' from 'Data Centers'. Data centers existing or under construction in Northern Virginia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ffda13ae2bb8433cb1c97258c6474f56
- Service: https://services5.arcgis.com/6MUPhDX27Ne3DNOw/arcgis/rest/services/Data_Centers/FeatureServer
- Layer: `Data_Centers` (`esriGeometryPoint`)
- Owner: `jkaneff_NVRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

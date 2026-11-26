# Jhtwcs

WorldWideView Rust data-source package for `arcgis.0ffa08f0ef1c.l0`.

ArcGIS FeatureServer layer 'JHTWCs' from 'JHTWCs_WFL1'. Version 1 launch for RISE24 in May 2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ffa08f0ef1c45049276dc358b598246
- Service: https://services1.arcgis.com/EhkUu6sHoRi5xjBh/arcgis/rest/services/JHTWCs_WFL1/FeatureServer
- Layer: `JHTWCs` (`esriGeometryPoint`)
- Owner: `brysons@uncw.edu_UNCW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

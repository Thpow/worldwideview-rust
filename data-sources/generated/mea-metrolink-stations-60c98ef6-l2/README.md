# MEA — Metrolink Stations

WorldWideView Rust data-source package for `arcgis.60c98ef6dd23.l2`.

ArcGIS FeatureServer layer 'Metrolink Stations' from 'MEA'. equity atlas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60c98ef6dd23480e9239074136b2b62a
- Service: https://services3.arcgis.com/AJe2vMd7JkPFEwo7/arcgis/rest/services/Metrolink_Equity_Atlas_WFL1/FeatureServer
- Layer: `Metrolink Stations` (`esriGeometryPoint`)
- Owner: `MapAdmin_SCRRA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

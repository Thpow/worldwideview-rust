# WRC ADV publicview — WRC ADV

WorldWideView Rust data-source package for `arcgis.0c0dcce2d5de.l0`.

ArcGIS FeatureServer layer 'WRC_ADV' from 'WRC_ADV_publicview'. WRC mitigation of abandoned and derelict vessels - public view.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c0dcce2d5de49959910735c72d7c661
- Service: https://services1.arcgis.com/YfqBAUM5nWR3yhGP/arcgis/rest/services/WRC_ADV_publicview/FeatureServer
- Layer: `WRC_ADV` (`esriGeometryPoint`)
- Owner: `anna.stefanowicz@ncwildlife.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

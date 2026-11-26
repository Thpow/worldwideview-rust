# Oregon Wildland Urban Interface (WUI) — Oregon WUI

WorldWideView Rust data-source package for `arcgis.3e9936d17644.l0`.

ArcGIS FeatureServer layer 'Oregon_WUI' from 'Oregon Wildland Urban Interface (WUI)'. This dataset updates the wildland urban interface (WUI) areas for the state of Oregon to identify WUI communities and determine current wildfire hazard...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e9936d176444a1a92dbff96666966ca
- Service: https://services1.arcgis.com/CD5mKowwN6nIaqd8/arcgis/rest/services/HVRA_Source_Data_Oregon_WUI/FeatureServer
- Layer: `Oregon_WUI` (`esriGeometryPolygon`)
- Owner: `lindsjor@oregonstate.edu_OSUGISci`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

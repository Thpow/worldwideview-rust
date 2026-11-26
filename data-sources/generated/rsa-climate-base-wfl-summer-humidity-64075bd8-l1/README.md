# RSA Climate Base WFL — Summer Humidity

WorldWideView Rust data-source package for `arcgis.64075bd86084.l1`.

ArcGIS FeatureServer layer 'Summer Humidity' from 'RSA_Climate_Base_WFL'. Base map of South African Climate Data for producing web apps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64075bd860844264b6699be60a1964bc
- Service: https://services5.arcgis.com/QatsERurmMaOo14Q/arcgis/rest/services/RSA_Climate_Base_WFL/FeatureServer
- Layer: `Summer Humidity` (`esriGeometryPolyline`)
- Owner: `CLudick_CSIR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

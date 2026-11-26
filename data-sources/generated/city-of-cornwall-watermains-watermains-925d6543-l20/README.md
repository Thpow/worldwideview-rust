# City of Cornwall Watermains

WorldWideView Rust data-source package for `arcgis.925d6543aff8.l20`.

ArcGIS FeatureServer layer 'Watermains' from 'City of Cornwall Watermains'. Watermain segments for the City of Cornwall drinking water distribution system, including asset details such as material, diameter, age, ownership, and status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=925d6543aff84193af3e7dd6ff506401
- Service: https://services2.arcgis.com/tPtW2sjE3XOR63A7/arcgis/rest/services/WatermainsNew/FeatureServer
- Layer: `Watermains` (`esriGeometryPolyline`)
- Owner: `cityofcornwall`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

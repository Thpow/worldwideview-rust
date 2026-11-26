# Minneapolis Skyways — Minneapolis SkywaysW

WorldWideView Rust data-source package for `arcgis.695c293e3b88.l0`.

ArcGIS FeatureServer layer 'Minneapolis_SkywaysW' from 'Minneapolis Skyways'. Feature service displaying the skyway and tunnel system throughout the downtown Minneapolis central business district.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=695c293e3b884f9da0fd2cd5c75f32e2
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/Minneapolis_SkywaysW/FeatureServer
- Layer: `Minneapolis_SkywaysW` (`esriGeometryPolyline`)
- Owner: `City_of_Minneapolis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

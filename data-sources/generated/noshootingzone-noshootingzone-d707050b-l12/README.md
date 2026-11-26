# No Shooting Zone

WorldWideView Rust data-source package for `arcgis.d707050b5f09.l12`.

ArcGIS FeatureServer layer 'NoShootingZone' from 'NoShootingZone'. Essex no firearms zone

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d707050b5f0942d8a0328664752ba083
- Service: https://services.arcgis.com/z8Nbx7hh0fUU8eDy/arcgis/rest/services/NoShootingZoneWGS84/FeatureServer
- Layer: `NoShootingZone` (`esriGeometryPolygon`)
- Owner: `lundy64`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Township Boundary — Municipal Boundary

WorldWideView Rust data-source package for `arcgis.48d8f1ba723d.l62`.

ArcGIS FeatureServer layer 'MunicipalBoundary' from 'TownshipBoundary'. Municipal boundary for the Pittsfield Township.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48d8f1ba723d4b71b5440cf78d833fdd
- Service: https://services1.arcgis.com/ZyuQAFDZ3HsELH0k/arcgis/rest/services/TownshipBoundary/FeatureServer
- Layer: `MunicipalBoundary` (`esriGeometryPolygon`)
- Owner: `user_PCT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

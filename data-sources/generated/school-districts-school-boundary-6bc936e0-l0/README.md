# School Districts — School Boundary

WorldWideView Rust data-source package for `arcgis.6bc936e05323.l0`.

ArcGIS FeatureServer layer 'School Boundary' from 'School Districts'. Wayne County Ohio School Districts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6bc936e053234ac88ef9bb380bda64d9
- Service: https://services6.arcgis.com/WiOy9S7NUTWyXUe4/arcgis/rest/services/School_Districts/FeatureServer
- Layer: `School Boundary` (`esriGeometryPolygon`)
- Owner: `WayneCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

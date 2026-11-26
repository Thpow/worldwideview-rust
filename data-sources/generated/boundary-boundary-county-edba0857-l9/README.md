# Boundary — Boundary County

WorldWideView Rust data-source package for `arcgis.edba08573145.l9`.

ArcGIS FeatureServer layer 'Boundary_County' from 'Boundary'. Wallowa County Boundary Layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=edba0857314546be8bf86bdc87d8c31b
- Service: https://services8.arcgis.com/IMdJDKFYUN1k5T2P/arcgis/rest/services/Boundary/FeatureServer
- Layer: `Boundary_County` (`esriGeometryPolygon`)
- Owner: `apgis_wallowacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Town Boundary: WhitbyTownBoundary

WorldWideView Rust data-source package for `arcgis.a313560a2dae.l0`.

ArcGIS FeatureServer layer 'WhitbyTownBoundary' from 'Town Boundary'. The Town of Whitby Boundary feature layer displays a spatial representation of the Town’s defined border.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a313560a2dae44ee919a1f69b760cd67
- Service: https://services5.arcgis.com/ATdLnvuMRJk8AGkQ/arcgis/rest/services/WhitbyTownBoundary/FeatureServer
- Layer: `WhitbyTownBoundary` (`esriGeometryPolygon`)
- Owner: `WhitbyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

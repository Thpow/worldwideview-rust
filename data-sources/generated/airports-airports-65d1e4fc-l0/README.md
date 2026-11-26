# Airports (FX.AuthData)

WorldWideView Rust data-source package for `arcgis.65d1e4fcb7ad.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. The primary purpose of the airports layer is to identify the boundary of the airport facility as well as the runways and taxiways that exist on the airport facility. This is also used to identify impervious surfaces.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65d1e4fcb7ad491f964cc6d18043102f
- Service: https://services1.arcgis.com/ioennV6PpG5Xodq0/arcgis/rest/services/Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPolygon`)
- Owner: `FX.AuthData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

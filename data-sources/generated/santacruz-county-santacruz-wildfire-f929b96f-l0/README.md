# SantaCruz County — SantaCruz Wildfire

WorldWideView Rust data-source package for `arcgis.f929b96f3910.l0`.

ArcGIS FeatureServer layer 'SantaCruz_Wildfire' from 'SantaCruz_County'. Santa cruz maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f929b96f39104f6099a4029996015aa1
- Service: https://services5.arcgis.com/iVWY5ObSXSes3SAB/arcgis/rest/services/SantaCruz_County/FeatureServer
- Layer: `SantaCruz_Wildfire` (`esriGeometryPolygon`)
- Owner: `limaw25`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

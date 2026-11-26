# Airport Impact Area: Airport Impact Area

WorldWideView Rust data-source package for `arcgis.b3ce8f833f86.l0`.

ArcGIS FeatureServer layer 'Airport Impact Area' from 'Airport Impact Area'. This data set is intended to be used to locate what areas are affected by the Airport Impact Area (AIA) for the Charlottesville-Albemarle Airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3ce8f833f8648f9b3ff59830c3f54cc
- Service: https://services2.arcgis.com/khVz7mitcPJHUnlM/arcgis/rest/services/Airport_Impact_Area/FeatureServer
- Layer: `Airport Impact Area` (`esriGeometryPolygon`)
- Owner: `AGOL_Data_Publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Cities and Towns in San Bernardino County (Incorporated Areas) — CityComm

WorldWideView Rust data-source package for `arcgis.163c5ea6187f.l0`.

ArcGIS FeatureServer layer 'CityComm' from 'Cities and Towns in San Bernardino County (Incorporated Areas)'. This dataset contains the boundaries of incorporated areas (cities and towns) in San Bernardino County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=163c5ea6187f4c6fbd6943fa3eff3753
- Service: https://services.arcgis.com/aA3snZwJfFkVyDuP/arcgis/rest/services/Cities_and_Towns_in_San_Bernardino_County/FeatureServer
- Layer: `CityComm` (`esriGeometryPolygon`)
- Owner: `County_Of_San_Bernardino`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

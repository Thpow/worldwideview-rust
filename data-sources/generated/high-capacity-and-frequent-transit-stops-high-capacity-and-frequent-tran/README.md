# High Capacity and Frequent Transit Stops: High Capacity and Frequent Transit Stops

WorldWideView Rust data-source package for `arcgis.8922de720121.l0`.

ArcGIS FeatureServer layer 'High Capacity and Frequent Transit Stops' from 'High Capacity and Frequent Transit Stops'. High capacity and frequent transit stops used to create a half-mile walkshed area. Used to determine density and dimensional development standards in unincorporated King County as detailed in KCC chapter 21A.12.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8922de720121448189124cc3cbc07484
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/HCFT_STOPS_POINT_3031/FeatureServer
- Layer: `High Capacity and Frequent Transit Stops` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

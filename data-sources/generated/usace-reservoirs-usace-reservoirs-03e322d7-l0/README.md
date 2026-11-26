# USACE Reservoirs

WorldWideView Rust data-source package for `arcgis.03e322d7e89b.l0`.

ArcGIS FeatureServer layer 'USACE Reservoirs' from 'USACE Reservoirs'. Boundary data for Corps owned and operated reservoirs. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03e322d7e89b48a9b48e9c3f4bcaf29e
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/usace_rez/FeatureServer
- Layer: `USACE Reservoirs` (`esriGeometryPolygon`)
- Owner: `usace_erd_aep`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

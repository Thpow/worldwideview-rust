# Snow Emergency Parking — SnowParking

WorldWideView Rust data-source package for `arcgis.53ebc23fcc65.l0`.

ArcGIS FeatureServer layer 'SnowParking' from 'Snow Emergency Parking'. Snow emergency parking locations. Updated by City of Boston in January 2019. These locations include both private garages and municipal lots 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53ebc23fcc654111b642f70e61c63852
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/SnowParking/FeatureServer
- Layer: `SnowParking` (`esriGeometryPoint`)
- Owner: `BostonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

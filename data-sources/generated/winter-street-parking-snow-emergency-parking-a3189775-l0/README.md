# Winter Street Parking — Snow Emergency Parking

WorldWideView Rust data-source package for `arcgis.a3189775e0ea.l0`.

ArcGIS FeatureServer layer 'Snow Emergency Parking' from 'Winter Street Parking'. Layers describe various parking scenarios depending on snow conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3189775e0ea4f00aeabb83fbab53525
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/WinterStreetParking/FeatureServer
- Layer: `Snow Emergency Parking` (`esriGeometryPolyline`)
- Owner: `Al.Davison@ci.stpaul.mn.us_stpaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

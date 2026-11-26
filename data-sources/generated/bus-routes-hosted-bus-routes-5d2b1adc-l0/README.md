# Bus Routes Hosted — Bus Routes

WorldWideView Rust data-source package for `arcgis.5d2b1adcd6fb.l0`.

ArcGIS FeatureServer layer 'Bus Routes' from 'Bus_Routes_Hosted'. Currently Active MOA Bus Routes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d2b1adcd6fb4ccebcdb018819e392b9
- Service: https://services2.arcgis.com/Ce3DhLRthdwbHlfF/arcgis/rest/services/Bus_Routes_Hosted/FeatureServer
- Layer: `Bus Routes` (`esriGeometryPolyline`)
- Owner: `MOA_HostedServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

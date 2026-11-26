# Quabbin Reservoir Boat Fishing Limit — QUAB Fishing Limits

WorldWideView Rust data-source package for `arcgis.fede7e87b60d.l0`.

ArcGIS FeatureServer layer 'QUAB_FishingLimits' from 'Quabbin Reservoir Boat Fishing Limit'. This feature shows the location of buoys marking the reservoir fishing area limit. No public fishing boats are allowed beyond these buoys.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fede7e87b60d44f6b0815b3d3c7b6e0f
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Quabbin_Reservoir_Boat_Fishing_Limit/FeatureServer
- Layer: `QUAB_FishingLimits` (`esriGeometryPolyline`)
- Owner: `DWSP_phil.lamothe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

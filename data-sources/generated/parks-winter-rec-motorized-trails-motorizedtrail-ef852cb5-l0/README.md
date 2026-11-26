# PARKS - Winter Rec Motorized Trails — Motorized Trail

WorldWideView Rust data-source package for `arcgis.ef852cb51126.l0`.

ArcGIS FeatureServer layer 'MotorizedTrail' from 'PARKS - Winter Rec Motorized Trails'. Motorized winter recreation trails in Washington State. This layer is a public view of the master dataset and updates in real time as changes are made to the authoritative source. It provides an up‑to‑date representation of the underlying data while maintaining the integrity and security of the master dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef852cb511264942bc3b8ab57f1ff478
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/PARKS__Winter_Rec_Motorized_Trails/FeatureServer
- Layer: `MotorizedTrail` (`esriGeometryPolyline`)
- Owner: `Neil.Lasley@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

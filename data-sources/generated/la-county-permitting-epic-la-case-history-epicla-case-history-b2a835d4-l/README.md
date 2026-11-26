# LA County Permitting (EPIC-LA Case History)

WorldWideView Rust data-source package for `arcgis.b2a835d49c19.l0`.

ArcGIS FeatureServer layer 'EPICLA_Case_History' from 'LA County Permitting (EPIC-LA Case History)'. This contains a subset of the plan and permit cases from different LA County departments. These cases are started by public applicants or county staff, usually tied to an address or parcel, to track individual developments. For geometry that was originally a line or polygon, the center-points or centroids of the cases are present in this layer. Dat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2a835d49c194029a525fb60cf24aa59
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/EPIC-LA_Case_History_view/FeatureServer
- Layer: `EPICLA_Case_History` (`esriGeometryPoint`)
- Owner: `dpwgis_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

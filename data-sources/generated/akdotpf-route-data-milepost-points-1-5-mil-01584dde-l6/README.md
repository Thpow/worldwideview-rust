# AKDOTPF_Route_Data: Milepost Points > 1:5 mil

WorldWideView Rust data-source package for `arcgis.01584dde2adb.l6`.

ArcGIS FeatureServer layer 'Milepost Points > 1:5 mil' from 'AKDOTPF_Route_Data'. To have spatially correct centerlines and data along the roadways (bridges, mileposts, intersections) in Alaska.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01584dde2adb444196c9e483d623f310
- Service: https://services.arcgis.com/r4A0V7UzH9fcLVvv/arcgis/rest/services/AKDOTPF_Route_Data/FeatureServer
- Layer: `Milepost Points > 1:5 mil` (`esriGeometryPoint`)
- Owner: `AKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

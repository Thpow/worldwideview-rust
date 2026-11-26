# RGP Site Visits

WorldWideView Rust data-source package for `arcgis.034bebd5ac49.l7`.

ArcGIS FeatureServer layer 'RGP Site Visits' from 'RGP_Site_Visits'. Locations of property examinations carried out by the Ontario Geological Survey’s Resident Geologist Program (RGP) from the 1960s to present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=034bebd5ac4946798dc9f860042f6b6c
- Service: https://services2.arcgis.com/zVN3OC2fz0Sgv7ip/arcgis/rest/services/RGP_Site_Visits/FeatureServer
- Layer: `RGP Site Visits` (`esriGeometryPoint`)
- Owner: `dorlandge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

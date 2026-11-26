# NI First Order Coastal Cell Delineation — Coastal Cell Limits

WorldWideView Rust data-source package for `arcgis.17cfb03ac16d.l0`.

ArcGIS FeatureServer layer 'Coastal Cell Limits' from 'NI First Order Coastal Cell Delineation'. First order coastal cell boundaries for the entire Northern Ireland coastline.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17cfb03ac16d47a68278f07ae3b93375
- Service: https://services-eu1.arcgis.com/kswen6BYexuc1SUk/arcgis/rest/services/NI_First_Order_Cells_Delineation/FeatureServer
- Layer: `Coastal Cell Limits` (`esriGeometryPolyline`)
- Owner: `DAERA_OpenContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

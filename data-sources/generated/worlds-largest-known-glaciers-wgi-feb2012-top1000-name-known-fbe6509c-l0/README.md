# Worlds Largest Known Glaciers

WorldWideView Rust data-source package for `arcgis.fbe6509c7e14.l0`.

ArcGIS FeatureServer layer 'wgi_feb2012_top1000_name_known' from 'Worlds Largest Known Glaciers'. The world's 1000 largest glaciers, which are named and have a known tongue activity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fbe6509c7e144812aecbf9e7f053cbb9
- Service: https://services6.arcgis.com/T8YQJgvRBuOztSrZ/arcgis/rest/services/Worlds_Largest_Known_Glaciers/FeatureServer
- Layer: `wgi_feb2012_top1000_name_known` (`esriGeometryPoint`)
- Owner: `anna.kp_macmillan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

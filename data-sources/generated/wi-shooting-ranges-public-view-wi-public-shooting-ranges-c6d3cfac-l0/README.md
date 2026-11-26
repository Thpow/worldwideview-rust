# WI Shooting Ranges Public VIEW — WI Public Shooting Ranges

WorldWideView Rust data-source package for `arcgis.c6d3cfaca7f2.l0`.

ArcGIS FeatureServer layer 'WI_Public_Shooting_Ranges' from 'WI_Shooting_Ranges_PUBLIC_VIEW'. Shooting ranges in Wisconsin that are open to the public at least part of the time

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6d3cfaca7f2403eba7e0fc3d9b792c0
- Service: https://services5.arcgis.com/Ul9AyFFeFTjf08DW/arcgis/rest/services/WI_Public_Shooting_Ranges_PUBLIC_VIEW/FeatureServer
- Layer: `WI_Public_Shooting_Ranges` (`esriGeometryPoint`)
- Owner: `Wi_DNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

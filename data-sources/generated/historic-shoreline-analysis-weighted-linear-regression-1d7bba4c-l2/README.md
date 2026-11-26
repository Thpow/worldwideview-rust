# Historic Shoreline Analysis — Weighted Linear Regression

WorldWideView Rust data-source package for `arcgis.1d7bba4c40b5.l2`.

ArcGIS FeatureServer layer 'Weighted Linear Regression' from 'Historic Shoreline Analysis'. Historical shoreline analysis of the Northern Ireland coastline based on all available Ordnance Survey maps and aerial imagery information. Analysis looked at position and geometry over annual to decadal time periods, providing a dynamic picture of how the coastline has changed since the start of the early 1800s.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d7bba4c40b541a486c874dee45c7046
- Service: https://services-eu1.arcgis.com/kswen6BYexuc1SUk/arcgis/rest/services/Historic_Shoreline_Analysis/FeatureServer
- Layer: `Weighted Linear Regression` (`esriGeometryPolyline`)
- Owner: `DAERA_OpenContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

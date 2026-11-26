# AlexRenew Interceptors — Alex Renew Interceptors WGS84

WorldWideView Rust data-source package for `arcgis.64b9f5cec1cb.l6`.

ArcGIS FeatureServer layer 'AlexRenewInterceptorsWGS84' from 'AlexRenew Interceptors'. Line layer depicting the locations of AlexRenew-owned interceptors in Alexandria. Interceptors transfer wastewater to AlexRenew for treatment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64b9f5cec1cb498aafb69c9be5d0e483
- Service: https://services8.arcgis.com/gPxDs3sbKpglnSk7/arcgis/rest/services/AlexRenew_Interceptors_2/FeatureServer
- Layer: `AlexRenewInterceptorsWGS84` (`esriGeometryPolyline`)
- Owner: `dorothy.punderson_alexrenew`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

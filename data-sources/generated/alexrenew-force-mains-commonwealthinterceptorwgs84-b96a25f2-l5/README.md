# AlexRenew Force Mains — Commonwealth Interceptor WGS84

WorldWideView Rust data-source package for `arcgis.b96a25f2a142.l5`.

ArcGIS FeatureServer layer 'CommonwealthInterceptorWGS84' from 'AlexRenew Force Mains'. Line layer depicting the locations of AlexRenew-owned force mains in Alexandria.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b96a25f2a142485ab16382b010e1150b
- Service: https://services8.arcgis.com/gPxDs3sbKpglnSk7/arcgis/rest/services/AlexRenew_Interceptors/FeatureServer
- Layer: `CommonwealthInterceptorWGS84` (`esriGeometryPolyline`)
- Owner: `dorothy.punderson_alexrenew`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

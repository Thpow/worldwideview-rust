# Document The Floods

WorldWideView Rust data-source package for `arcgis.e6e9456969d1.l0`.

ArcGIS FeatureServer layer 'Document_The_Floods' from 'Document The Floods'. A citizen science service for reporting flood observations, photos, and environmental conditions across Broward County, Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6e9456969d145be90075b71db915f2d
- Service: https://services.arcgis.com/JMAJrTsHNLrSsWf5/arcgis/rest/services/Document_The_Floods_public_data_view/FeatureServer
- Layer: `Document_The_Floods` (`esriGeometryPoint`)
- Owner: `resilience_BCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

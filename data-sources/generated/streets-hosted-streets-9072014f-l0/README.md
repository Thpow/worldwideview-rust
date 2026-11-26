# Streets Hosted — Streets

WorldWideView Rust data-source package for `arcgis.9072014f7406.l0`.

ArcGIS FeatureServer layer 'Streets' from 'Streets_Hosted'. Municipality of Anchorage - Streets

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9072014f74064419b0641bfc701f0ebd
- Service: https://services2.arcgis.com/Ce3DhLRthdwbHlfF/arcgis/rest/services/Streets_Hosted/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `MOA_HostedServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

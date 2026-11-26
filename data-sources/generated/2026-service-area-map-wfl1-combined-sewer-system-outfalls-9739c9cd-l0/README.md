# 2026 Service Area Map — Combined Sewer System Outfalls

WorldWideView Rust data-source package for `arcgis.9739c9cda8da.l0`.

ArcGIS FeatureServer layer 'Combined Sewer System Outfalls' from '2026 Service Area Map_WFL1'. Map of the area AlexRenew serves, including AlexRenew sewersheds, Alexandria's legacy combined sewage areas, combined sewage outfalls, AlexRenew-owned interceptors, the RiverRenew tunnel, pumping stations, and sewers from Fairfax County that feed into AlexRenew.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9739c9cda8da40119d57b946fe0c914e
- Service: https://services8.arcgis.com/gPxDs3sbKpglnSk7/arcgis/rest/services/2026_Service_Area_Map_WFL1/FeatureServer
- Layer: `Combined Sewer System Outfalls` (`esriGeometryPoint`)
- Owner: `dorothy.punderson_alexrenew`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

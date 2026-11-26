# OS Open Roads — Motorway Junction

WorldWideView Rust data-source package for `arcgis.6d473f3e67c9.l0`.

ArcGIS FeatureServer layer 'Motorway Junction' from 'OS Open Roads'. OS Open Roads is a connected road network for Great Britain. Data last updated October 2026, data derived from the Ordnance Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d473f3e67c944c7af309f17fe055874
- Service: https://services.arcgis.com/qHLhLQrcvEnxjtPr/arcgis/rest/services/OS_OpenRoads/FeatureServer
- Layer: `Motorway Junction` (`esriGeometryPoint`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

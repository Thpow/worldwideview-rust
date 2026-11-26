# OS Open Rivers: OS Open Rivers

WorldWideView Rust data-source package for `arcgis.6048e8a5e29b.l0`.

ArcGIS FeatureServer layer 'OS Open Rivers' from 'OS Open Rivers'. OS Open Rivers is a generalised open water network showing the flow and the locations of rivers, streams, lakes and canals across the whole of Great Britain. Data from October 2026 provided by Ordnance Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6048e8a5e29b49b093e79f08c732f109
- Service: https://services.arcgis.com/qHLhLQrcvEnxjtPr/arcgis/rest/services/OS_OpenRivers/FeatureServer
- Layer: `OS Open Rivers` (`esriGeometryPolyline`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

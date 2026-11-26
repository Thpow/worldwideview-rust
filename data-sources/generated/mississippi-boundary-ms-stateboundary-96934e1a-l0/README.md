# Mississippi Boundary — MS State Boundary

WorldWideView Rust data-source package for `arcgis.96934e1a2673.l0`.

ArcGIS FeatureServer layer 'MS_StateBoundary' from 'Mississippi Boundary'. This Feature Layer outlines the boundary of the State of Mississippi.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96934e1a26734730b3131e90d715f7a7
- Service: https://services1.arcgis.com/fI7ToVSY6ywRM8Si/arcgis/rest/services/Mississippi_Boundary/FeatureServer
- Layer: `MS_StateBoundary` (`esriGeometryPolygon`)
- Owner: `cdsmith@mema.ms.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

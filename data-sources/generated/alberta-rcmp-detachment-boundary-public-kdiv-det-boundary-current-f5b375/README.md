# Alberta RCMP Detachment Boundary (Public) — KDIV DET Boundary Current

WorldWideView Rust data-source package for `arcgis.f5b375674243.l0`.

ArcGIS FeatureServer layer 'KDIV_DET_Boundary_Current' from 'Alberta RCMP Detachment Boundary (Public)'. Feature layer that includes all Alberta RCMP (K Division) Detachment Area Boundaries, both municipal and rural/provincial contracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5b3756742434c1093f03f53808cbb7c
- Service: https://services6.arcgis.com/StepKrWd3Rx3tD1a/arcgis/rest/services/K_Division_Detachment_Boundary_Edit/FeatureServer
- Layer: `KDIV_DET_Boundary_Current` (`esriGeometryPolygon`)
- Owner: `Alberta_RCMP.GRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

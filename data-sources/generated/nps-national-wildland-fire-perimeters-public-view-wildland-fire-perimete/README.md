# NPS National Wildland Fire Perimeters (Public View) — Wildland Fire Perimeters

WorldWideView Rust data-source package for `arcgis.098ebc8e5611.l0`.

ArcGIS FeatureServer layer 'Wildland Fire Perimeters' from 'NPS National Wildland Fire Perimeters (Public View)'. Wildfire perimeter data for all NPS units through 1/1/2020. Data is managed by the NPS Fire GIS Program. OPEN Data View service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=098ebc8e561143389ca3d42be3707caa
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/NPS_National_Wildland_Fire_Perimeters_FLAT_view/FeatureServer
- Layer: `Wildland Fire Perimeters` (`esriGeometryPolygon`)
- Owner: `NPS_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Fire hazard

WorldWideView Rust data-source package for `arcgis.9e593a106caa.l0`.

ArcGIS FeatureServer layer 'fr' from 'Fire_hazard'. This is the class project to Assess burn scars with satellite imagery. This is made by Arjun Bhandari as the class assignment following the steps from "https://learn.arcgis.com/en/projects/assess-burn-scars-with-satellite-imagery/"

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e593a106caa4e67bb66cd896eccc810
- Service: https://services6.arcgis.com/Zv0RIYAGQwkwOGPJ/arcgis/rest/services/Fire_hazard/FeatureServer
- Layer: `fr` (`esriGeometryPolygon`)
- Owner: `abhanda4_OleMiss`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

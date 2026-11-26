# MidBris — Dams and weirs

WorldWideView Rust data-source package for `arcgis.dbd62ef2d83d.l7`.

ArcGIS FeatureServer layer 'Dams and weirs' from 'MidBris'. This is a Hosted Feature Service for the MidBrisbane Walking the Landscape Map Journal

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbd62ef2d83d4d53a5038c89cf344f50
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/MidBris/FeatureServer
- Layer: `Dams and weirs` (`esriGeometryPoint`)
- Owner: `wetlands_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

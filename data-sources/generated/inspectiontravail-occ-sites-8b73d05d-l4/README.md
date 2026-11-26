# Inspection Travail OCC — sites

WorldWideView Rust data-source package for `arcgis.8b73d05dc064.l4`.

ArcGIS FeatureServer layer 'sites' from 'InspectionTravail_OCC'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b73d05dc0644f6aa4e60b73469c9552
- Service: https://services6.arcgis.com/GchPt65iKnkhPRYZ/arcgis/rest/services/InspectionTravail_OCC/FeatureServer
- Layer: `sites` (`esriGeometryPoint`)
- Owner: `matthieu.andre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

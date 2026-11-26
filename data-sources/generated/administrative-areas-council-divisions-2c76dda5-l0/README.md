# Administrative Areas — Council Divisions

WorldWideView Rust data-source package for `arcgis.2c76dda5670a.l0`.

ArcGIS FeatureServer layer 'Council Divisions' from 'Administrative Areas'. Administrative Areas represents various types of boundaries within the County of Grande Prairie and Region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c76dda5670a4cf097fd6bd7a7e40c03
- Service: https://services6.arcgis.com/oiVuijfxaA4YgJMi/arcgis/rest/services/Administrative_Areas/FeatureServer
- Layer: `Council Divisions` (`esriGeometryPolygon`)
- Owner: `countygp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

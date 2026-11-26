# Tinian GIS Layers — Facility Site Points

WorldWideView Rust data-source package for `arcgis.44c17dc7826a.l0`.

ArcGIS FeatureServer layer 'Facility Site Points' from 'Tinian GIS Layers'. This is an aggregation of GIS data layers that BECQ has for Tinian.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44c17dc7826a422d8888939f9bac3948
- Service: https://services.arcgis.com/qchgHH9IIeiivY5M/arcgis/rest/services/TinianGISData_WFL/FeatureServer
- Layer: `Facility Site Points` (`esriGeometryPoint`)
- Owner: `CRMOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

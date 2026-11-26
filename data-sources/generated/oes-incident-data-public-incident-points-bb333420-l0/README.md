# OES Incident Data Public — Incident Points

WorldWideView Rust data-source package for `arcgis.bb3334205d1a.l0`.

ArcGIS FeatureServer layer 'Incident Points' from 'OES Incident Data_Public'. This view layer is intended to be used in web maps that are shared publicly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb3334205d1a4adbb0420f59fad0d378
- Service: https://services2.arcgis.com/bYBANhmQGwSSLC0l/arcgis/rest/services/OES_Incident_Data_Public/FeatureServer
- Layer: `Incident Points` (`esriGeometryPoint`)
- Owner: `TCEOC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

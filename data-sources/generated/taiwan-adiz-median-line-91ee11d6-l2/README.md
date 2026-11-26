# Taiwan ADIZ — Median Line

WorldWideView Rust data-source package for `arcgis.91ee11d62ba6.l2`.

ArcGIS FeatureServer layer 'Median Line' from 'Taiwan ADIZ'. Webmap monitoring Chinese and Civilian air traffic in PACOM

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91ee11d62ba645cea21765e74329cf29
- Service: https://services7.arcgis.com/d8AvJ4L9dv7mDFsa/arcgis/rest/services/PACOM_Air_Traffic_Webmap_WFL1/FeatureServer
- Layer: `Median Line` (`esriGeometryPolyline`)
- Owner: `mmunson_velocity_gbd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

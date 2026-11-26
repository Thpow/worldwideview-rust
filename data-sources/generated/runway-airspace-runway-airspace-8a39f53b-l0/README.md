# Runway Airspace

WorldWideView Rust data-source package for `arcgis.8a39f53bbecc.l0`.

ArcGIS FeatureServer layer 'Runway_Airspace' from 'Runway Airspace'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a39f53bbecc49738758794f6086cfe8
- Service: https://services.arcgis.com/H9W1xrHipXQYSaRp/arcgis/rest/services/Runway_Airspace/FeatureServer
- Layer: `Runway_Airspace` (`esriGeometryPolygon`)
- Owner: `tyler.price_hutchgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

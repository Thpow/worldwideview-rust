# Seismic Retrofit Map Layers — Locations

WorldWideView Rust data-source package for `arcgis.54b7d82d30fe.l0`.

ArcGIS FeatureServer layer 'Locations' from 'Seismic_Retrofit_Map_Layers'. A list of buildings identified by building permit records and/or visual identification as buildings that may require strengthening to increase safety during an earthquake.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54b7d82d30fe490cae890d2037ba2a69
- Service: https://services1.arcgis.com/ntb1ZybmOdA9GyKm/arcgis/rest/services/Seismic_Retrofit_Map_Layers/FeatureServer
- Layer: `Locations` (`esriGeometryPolygon`)
- Owner: `smgov_agoladmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

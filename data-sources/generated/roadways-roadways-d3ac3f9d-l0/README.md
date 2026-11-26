# Roadways: Roadways

WorldWideView Rust data-source package for `arcgis.d3ac3f9d411a.l0`.

ArcGIS FeatureServer layer 'Roadways' from 'Roadways'. This dataset is all of the Functionally Classified Roads in the State of Oklahoma as recognized by the Oklahoma Department of Transportation. This dataset contains an aggregation of attributes from multiple departments to provide a consolidated set of information for any roadway.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3ac3f9d411a4570af55b98b049c1ac4
- Service: https://services6.arcgis.com/RBtoEUQ2lmN0K3GY/arcgis/rest/services/Roadways/FeatureServer
- Layer: `Roadways` (`esriGeometryPolyline`)
- Owner: `OKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

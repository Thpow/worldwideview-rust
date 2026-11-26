# TSRA Interactive Map — Property address

WorldWideView Rust data-source package for `arcgis.6d2d45004f63.l0`.

ArcGIS FeatureServer layer 'Property address' from 'TSRA Interactive Map V2_WFL1'. An interactive map for TSRA users. The map is zoomable and shows comprehensive island and reef names collected from a variety of reliable and unreliable sources such as google. Land parcels and road names are also included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d2d45004f6342c7920a9df7cb31f43b
- Service: https://services8.arcgis.com/S5OO39bIffTOZxdP/arcgis/rest/services/TSRA_Interactive_Map_V2_WFL1/FeatureServer
- Layer: `Property address` (`esriGeometryPoint`)
- Owner: `Melanie.STEWART@tsra.gov.au_lsmu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

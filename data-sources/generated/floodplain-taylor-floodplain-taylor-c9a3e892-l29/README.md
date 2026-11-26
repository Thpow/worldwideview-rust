# Floodplain Taylor

WorldWideView Rust data-source package for `arcgis.c9a3e892e32b.l29`.

ArcGIS FeatureServer layer 'Floodplain Taylor' from 'Floodplain Taylor'. Disclaimer: Please note the provided floodplain extents represent the 100-year storm event (i.e., 1% annual chance) riverine floodplains. These floodplains were generated using Atlas 14 rainfall data and generated in support of the Drainage Master Planning effort and are not intended to be used for regulatory purposes not do they replace the FEMA e

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9a3e892e32b4a05a3fe46f47764876b
- Service: https://services7.arcgis.com/SQVxkeGOcRYhZqOD/arcgis/rest/services/Floodplain_Taylor/FeatureServer
- Layer: `Floodplain Taylor` (`esriGeometryPolygon`)
- Owner: `CityOfTaylorGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

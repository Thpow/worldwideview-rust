# Indicator Data — Roads 2100 bufferzone

WorldWideView Rust data-source package for `arcgis.49be00c18480.l3`.

ArcGIS FeatureServer layer 'Roads_2100_bufferzone' from 'Indicator_Data_gdb'. This layer contains indicators information for the beach parks, these indicators are used to assess exposure and potential impacts of sea level rise on park assets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49be00c1848044d081487d431ff03b6b
- Service: https://services3.arcgis.com/fsrDo0QMPlK9CkZD/arcgis/rest/services/Indicator_Data_gdb/FeatureServer
- Layer: `Roads_2100_bufferzone` (`esriGeometryPolyline`)
- Owner: `KAErikson_MC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

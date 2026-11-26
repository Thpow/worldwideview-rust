# Trout Fishing — ADA Access

WorldWideView Rust data-source package for `arcgis.7e9c45d9721e.l0`.

ArcGIS FeatureServer layer 'ADA_Access' from 'Trout_Fishing'. This feature service contains layers associated with trout fishing in Georgia. Layers include ADA Access, Trout Stream, Non-Trout Stream, Special Regulations and Heavily Stocked.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e9c45d9721e47bc9a8edc0b8cfb83b6
- Service: https://services6.arcgis.com/9QlSLDqa0P1cHLhu/arcgis/rest/services/Trout_Fishing/FeatureServer
- Layer: `ADA_Access` (`esriGeometryPoint`)
- Owner: `courtney.balling_dnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

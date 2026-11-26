# Address

WorldWideView Rust data-source package for `arcgis.1b2d704f20a2.l0`.

ArcGIS FeatureServer layer 'Address' from 'Address'. The main purpose of this data is to support internal municipal applications, as well as regional emergency services, including E-911.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b2d704f20a243e19020f38756cdf3d3
- Service: https://services1.arcgis.com/E26PuSoie2Y7bbyI/arcgis/rest/services/Address/FeatureServer
- Layer: `Address` (`esriGeometryPoint`)
- Owner: `openMONCTONouvert`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

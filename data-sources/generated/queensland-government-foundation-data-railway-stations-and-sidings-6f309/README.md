# Queensland Government Foundation Data — Railway stations and sidings

WorldWideView Rust data-source package for `arcgis.6f3099d05a78.l66`.

ArcGIS FeatureServer layer 'Railway stations and sidings' from 'Queensland Government Foundation Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f3099d05a784cfbaa00e6a95b16dc6e
- Service: https://spatial-gis.information.qld.gov.au/arcgis/rest/services/Basemaps/FoundationData/FeatureServer
- Layer: `Railway stations and sidings` (`esriGeometryPoint`)
- Owner: `QueenslandGovernment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

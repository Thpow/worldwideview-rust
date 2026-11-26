# LCT Habitat - Utah State University — transects

WorldWideView Rust data-source package for `arcgis.2402ed651448.l0`.

ArcGIS FeatureServer layer 'transects' from 'LCT Habitat - Utah State University'. This data represents remote habitat surveys that were performed throughout Nevada in order to assist in the status assessment of Lahontan cutthroat trout (*Oncorhynchus clarkii henshawi*) habitat.These surveys provide a larger scale assessment of riverscape health by utilizing high-resolution drone products.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2402ed65144842ff9ec515d014f028ba
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/LCT_Habitat___Utah_State/FeatureServer
- Layer: `transects` (`esriGeometryPoint`)
- Owner: `matthew_heller@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# UBC Vancouver Campus Biodiversity Asset Map — GBIF occurrence

WorldWideView Rust data-source package for `arcgis.2f5986c07aa2.l1`.

ArcGIS FeatureServer layer 'GBIF_occurrence' from 'UBC Vancouver Campus Biodiversity Asset Map_WFL1'. This map is intended to aggregate spatial research data compiled by UBC students through the SEEDS Sustainability Program, relating to campus Biodiversity Assets. Biodiversity assets are defined as places, people, programs, and projects that enhance, conserve, and educate about biodiversity on campus.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f5986c07aa248dbabf84229b580e644
- Service: https://services2.arcgis.com/NlsizNmbMFiinWw4/arcgis/rest/services/UBC_Vancouver_Campus_Biodiversity_Asset_Map_WFL1/FeatureServer
- Layer: `GBIF_occurrence` (`esriGeometryPoint`)
- Owner: `bscheuf_UBC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

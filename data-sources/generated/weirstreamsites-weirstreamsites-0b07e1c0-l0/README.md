# Weir Stream Sites

WorldWideView Rust data-source package for `arcgis.0b07e1c09379.l0`.

ArcGIS FeatureServer layer 'WeirStreamSites' from 'WeirStreamSites'. FWS Northeast Region USGS Stream Gage Weirs identified as possible Aquatic Passage Barriers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b07e1c0937946838b7ba3e582ada672
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/WeirStreamSites/FeatureServer
- Layer: `WeirStreamSites` (`esriGeometryPoint`)
- Owner: `chris_castiglione@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

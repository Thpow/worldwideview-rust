# DARRP Cases — DARRP Public Cases

WorldWideView Rust data-source package for `arcgis.af18bbdedb0e.l0`.

ArcGIS FeatureServer layer 'DARRP_Public_Cases' from 'DARRP Cases'. Public-facing DARRP case records with location, incident, summary, and documentation details for environmental incidents across the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af18bbdedb0e4a2cb708f08d7ecd2607
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/DARRP_Cases/FeatureServer
- Layer: `DARRP_Public_Cases` (`esriGeometryPoint`)
- Owner: `renee.eaton_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

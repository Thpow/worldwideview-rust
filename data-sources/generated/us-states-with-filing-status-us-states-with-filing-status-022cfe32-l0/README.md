# US states with filing status

WorldWideView Rust data-source package for `arcgis.022cfe32db36.l0`.

ArcGIS FeatureServer layer 'US_states_with_filing_status' from 'US_states_with_filing_status'. This shapefile contains DOI filing status for different risk maps FSS 2.0, Enhanced Wildfire, Enhanced Hail, Enhanced Lightning, Enhanced Wind, Fire Station Type, Property Fire Score (PFS) and WF 3.0 also in different columns.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=022cfe32db364db096b82c4cc570a5fc
- Service: https://services1.arcgis.com/l1juZfIGcveLhEMc/arcgis/rest/services/US_states_with_filing_status/FeatureServer
- Layer: `US_states_with_filing_status` (`esriGeometryPolygon`)
- Owner: `sakompella@guidewire.com_haza82ee71b05972`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

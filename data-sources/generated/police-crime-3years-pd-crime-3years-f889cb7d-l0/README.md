# Police Crime 3Years — PD Crime 3Years

WorldWideView Rust data-source package for `arcgis.f889cb7dbc68.l0`.

ArcGIS FeatureServer layer 'PD_Crime_3Years' from 'Police_Crime_3Years'. This data is privatized and anonymized showing current-year-to-date and (2) two continuous years of archives of City of Sacramento crime data. This data is only to be used with the Crime Mapper App. Confidential reports and calls for service will also not have location information displayed in the Open Data Portal or Community Crime Map. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f889cb7dbc68439eb0de5f28ed0e9034
- Service: https://services5.arcgis.com/54falWtcpty3V47Z/arcgis/rest/services/Police_Crime_3Years/FeatureServer
- Layer: `PD_Crime_3Years` (`esriGeometryPoint`)
- Owner: `Publisher_SacCity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

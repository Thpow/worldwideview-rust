# Event Reporting Public Point

WorldWideView Rust data-source package for `arcgis.c612cb229006.l0`.

ArcGIS FeatureServer layer 'EventReportingPublicPoint' from 'EventReportingPublicPoint'. This point layer contains current incidents in Marin County which have been made public. There is a companion polygon layer which should always be used together with this point layer. The point layer contains most of the fields including the popup text and attachment. Content is driven from the Marin WebEOC system's Event Reporting board. This laye

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c612cb2290064fd6aab28827b9dd6d77
- Service: https://services6.arcgis.com/T8eS7sop5hLmgRRH/arcgis/rest/services/EventReportingPublicPoint/FeatureServer
- Layer: `EventReportingPublicPoint` (`esriGeometryPoint`)
- Owner: `OEM_MarinCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# PW Digital Gateway Study Area

WorldWideView Rust data-source package for `arcgis.4785a3b99d38.l0`.

ArcGIS FeatureServer layer 'DigitalGateway_StudyArea' from 'PW Digital Gateway Study Area'. This layer is intended for use during the review and processing of the PW Digital Gateway Study Area project initiated by the Board of County Supervisors. It shows the proposed boundary of a planning area for the development of data centers and a possible expansion of the existing Data Center Opportunity Zone Overlay District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4785a3b99d3840fe9690572d9fb6cc3a
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/DigitalGateway_StudyArea/FeatureServer
- Layer: `DigitalGateway_StudyArea` (`esriGeometryPolygon`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

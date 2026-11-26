# Digital Gateway Applications (jmccleary@pwcgov.org)

WorldWideView Rust data-source package for `arcgis.a3bcf98f5344.l0`.

ArcGIS FeatureServer layer 'DigitalGateway_Applications' from 'PW Digital Gateway Property Owner Requests 20220330'. This layer shows the property owner interest level in the CPA area for the PW Digital Gateway area. Three levels of participation are included: Parcels included in the original CPA application; parcels/property owners that have submitted written requests to be part of the area, and parcels/property owners that have not responded to outreach or have

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3bcf98f534449caa3bbda688ffbf19a
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/PW_Digital_Gateway_Property_Owner_Requests_20220330/FeatureServer
- Layer: `DigitalGateway_Applications` (`esriGeometryPolygon`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

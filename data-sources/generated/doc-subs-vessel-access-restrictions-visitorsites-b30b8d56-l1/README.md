# DOC Subs Vessel Access Restrictions — Visitor Sites

WorldWideView Rust data-source package for `arcgis.b30b8d560dad.l1`.

ArcGIS FeatureServer layer 'VisitorSites' from 'DOC Subs Vessel Access Restrictions'. This needs to be added into the Anchorages feature service (https://ethos.maps.arcgis.com/home/item.html?id=b18fbb82df4141409f4455a1526b346e) or possibly an Access feature service? Something related to access, visitors and tourism.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b30b8d560dad4ee4bd057874b256f11b
- Service: https://services9.arcgis.com/Qxxbq4eMHRtqnBg4/arcgis/rest/services/VesselAccessRestrictions/FeatureServer
- Layer: `VisitorSites` (`esriGeometryPolygon`)
- Owner: `Scott_Ethos`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

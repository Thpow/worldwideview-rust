# view Waterway Manage Areas Zone Map — Waterway Management Areas

WorldWideView Rust data-source package for `arcgis.0931f6a537cc.l0`.

ArcGIS FeatureServer layer 'WaterwayManagementAreas' from 'view_WaterwayManageAreasZoneMap'. Waterway Management Areas - Summarized for Waterway Zones and Rules Map. Contains information on waterway name, waterway management area name, Vessel Operating & Zone Rules Schedule Number if relevant, and conditional rules if present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0931f6a537cc4cb5a56598bd24e34aaa
- Service: https://services8.arcgis.com/vGm0HIi6EkFEEDDl/arcgis/rest/services/view_WaterwayManageAreasZoneMap/FeatureServer
- Layer: `WaterwayManagementAreas` (`esriGeometryPolygon`)
- Owner: `tsv.itsupport@transportsafety.vic.gov.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

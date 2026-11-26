# Opportunity Zones: Opportunity_Zones

WorldWideView Rust data-source package for `arcgis.ef1432998458.l13`.

ArcGIS FeatureServer layer 'Opportunity_Zones' from 'Opportunity Zones'. This service provides spatial data for all U.S. Decennial Census tracts designated as Qualified Opportunity Zones (QOZs) for purposes of §§ 1400Z–1 and 1400Z–2 of the Internal Revenue Code (the Code). Revenue Procedure 2018–16, 2018–9 I.R.B. 383, provided guidance to State CEOs on the eligibility criteria and procedure for making these nominations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef143299845841f8abb95969c01f88b5
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Opportunity_Zones/FeatureServer
- Layer: `Opportunity_Zones` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

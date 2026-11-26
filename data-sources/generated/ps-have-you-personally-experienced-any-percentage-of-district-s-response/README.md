# Verbal Abuse

WorldWideView Rust data-source package for `arcgis.ab389857ae1c.l1`.

ArcGIS FeatureServer layer 'PQ9: Verbal Abuse' from 'PS: Have you personally experienced any... [Percentage of District's Responses]'. Original Question: Have you personally experienced any of the following in the past 12 months?

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab389857ae1c43e0a6714c4da00344dd
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/PS_Have_you_personally_experienced_any_of_the_following_in_the_past_12_months/FeatureServer
- Layer: `PQ9: Verbal Abuse` (`esriGeometryPolygon`)
- Owner: `CPIO.Publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Waitaki Coastal Inundation Hazard

WorldWideView Rust data-source package for `arcgis.128044f22b0b.l30`.

ArcGIS FeatureServer layer 'WDCH2019_100_07_Extent' from 'Waitaki Coastal Inundation Hazard'. These layers display the inundation extent (modelled) across the populated areas of the Waitaki District coastline (Oamaru, Kakanui, Moeraki and Hampden) based on a 100 year average recurrence interval (ARI), extreme water levels (above mean sea level) and 3 different sea level rise scenarios (0.7, 1.1 and 1.3 m above present mean sea level).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=128044f22b0b4e5ba1945388def81b4d
- Service: https://services6.arcgis.com/ALxeDxaeNjQo1Mf0/arcgis/rest/services/Waitaki_Coastal_Inundation_Hazard/FeatureServer
- Layer: `WDCH2019_100_07_Extent` (`esriGeometryPolygon`)
- Owner: `OTAGOREGIONALCOUNCIL_ORCNZ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

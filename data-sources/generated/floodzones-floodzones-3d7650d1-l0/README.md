# Floodzones (Cityof Edinburg)

WorldWideView Rust data-source package for `arcgis.3d7650d1f60c.l0`.

ArcGIS FeatureServer layer 'FLOODZONES' from 'FLOODZONES'.  The FIRM is the basis for floodplain management, mitigation, and insurance activities for the National Flood Insurance Program (NFIP). Insurance applications include enforcement of the mandatory purchase requirement of the Flood Disaster Protection Act which "... requires the puchase of flood insurance by property owners who are being assisted by 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d7650d1f60c48fea5ca3ca75f8bb91f
- Service: https://services7.arcgis.com/z3I4HxFCWafiHSiG/arcgis/rest/services/FLOODZONES/FeatureServer
- Layer: `FLOODZONES` (`esriGeometryPolygon`)
- Owner: `CityofEdinburg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

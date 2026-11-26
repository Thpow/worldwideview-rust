# Building 2024B — Buildings

WorldWideView Rust data-source package for `arcgis.95a445c4b401.l37`.

ArcGIS FeatureServer layer 'Buildings' from 'Building_2024B'. The purpose of this data is to serve as a basemap for the University of Connecticut. Buildings in this layer are buildings only located on UConn land in Mansfield. They are categorized as general buildings, decks and porches, foundations, and outbuildings. Additionally, the general buildings in this layer are categorized as Academic, Administrative

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95a445c4b401468cb37c06df8ff8370d
- Service: https://services1.arcgis.com/6ItOFXGFmdtfeOZb/arcgis/rest/services/Building_2024B/FeatureServer
- Layer: `Buildings` (`esriGeometryPolygon`)
- Owner: `elm10016_connecticut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

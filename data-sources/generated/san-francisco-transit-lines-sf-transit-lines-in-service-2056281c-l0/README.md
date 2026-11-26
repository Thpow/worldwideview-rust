# San Francisco transit lines — SF Transit Lines In Service

WorldWideView Rust data-source package for `arcgis.2056281c75a2.l0`.

ArcGIS FeatureServer layer 'SF_Transit_Lines_In_Service' from 'San Francisco transit lines'. Transit lines (BART, Caltrain, Muni Metro) of San Francisco which are in service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2056281c75a24b429cb3d491d6169beb
- Service: https://services2.arcgis.com/cFEFS0EWrhfDeVw9/arcgis/rest/services/FL__3857__US_SanFrancisco__Transit_lines_in_service/FeatureServer
- Layer: `SF_Transit_Lines_In_Service` (`esriGeometryPolyline`)
- Owner: `scene_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

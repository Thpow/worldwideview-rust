# Railway Lines — hotosm civ railways lines

WorldWideView Rust data-source package for `arcgis.397aa2a1efa1.l0`.

ArcGIS FeatureServer layer 'hotosm_civ_railways_lines' from 'Railway Lines'. HOTOSM Côte d'Ivoire Railways (OpenStreetMap Export) OpenStreetMap exports for use in GIS applications. Downloaded from HDX on 05/07//2021 This theme includes all OpenStreetMap features in this area matching: railway IN ('rail','subway','station') Features may have these attributes: source ele addr:city operator:type addr:full layer name railway Th

- ArcGIS item: https://www.arcgis.com/home/item.html?id=397aa2a1efa140e5992910fccc2028ee
- Service: https://services6.arcgis.com/C0HVLQJI37vYnazu/arcgis/rest/services/Railway_Lines/FeatureServer
- Layer: `hotosm_civ_railways_lines` (`esriGeometryPolyline`)
- Owner: `sven.schmitz-leuffen_uneplive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

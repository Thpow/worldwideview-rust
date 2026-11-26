# World Earthquakes

WorldWideView Rust data-source package for `arcgis.23b8104c537c.l0`.

ArcGIS FeatureServer layer 'Earthquakes2008_2018Above2_5_URLDateTimeDepth_3DZDomain' from 'World Earthquakes'. World Earthquakes 2008-2018 with magnitude higher than 2.5

- ArcGIS item: https://www.arcgis.com/home/item.html?id=23b8104c537c4a53a49c2eb8dc190f06
- Service: https://services2.arcgis.com/cFEFS0EWrhfDeVw9/arcgis/rest/services/World_Earthquakes/FeatureServer
- Layer: `Earthquakes2008_2018Above2_5_URLDateTimeDepth_3DZDomain` (`esriGeometryPoint`)
- Owner: `scene_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

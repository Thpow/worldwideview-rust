# Kitchener avalanche debris area

WorldWideView Rust data-source package for `arcgis.1396babc7c6a.l10`.

ArcGIS FeatureServer layer 'Avalanche debris area' from 'Kitchener avalanche debris area'. July 2022 avalanche cycle, Kitchener Path, avalanche debris area digitized from post-event UAV survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1396babc7c6a46758c98450b3f2562c0
- Service: https://services1.arcgis.com/NIkwK16KnqB4PR1J/arcgis/rest/services/Kitchener_avalanche_debris_area/FeatureServer
- Layer: `Avalanche debris area` (`esriGeometryPolygon`)
- Owner: `aubrey.miller_otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

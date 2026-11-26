# Maine Seabird Nesting Islands

WorldWideView Rust data-source package for `arcgis.18042bb789b1.l0`.

ArcGIS FeatureServer layer 'Maine Seabird Nesting Islands' from 'Seabird Nesting Islands'. Seabird nesting islands (SNI) in organized townships that qualify as Significant Wildlife Habitat under Maine's Natural Resource Protection Act (NRPA) as mapped by the Maine Department of Inland Fisheries and Wildlife.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18042bb789b14f428a07a27ccd566319
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/SNI/FeatureServer
- Layer: `Maine Seabird Nesting Islands` (`esriGeometryPolygon`)
- Owner: `Jason.Czapiga@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
